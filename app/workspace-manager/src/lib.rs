//! # DataForge Workspace Manager
//!
//! The Application-layer owner of *open Workspaces* (`docs/02_ARCHITECTURE.md`
//! §20). `WorkspaceService` provides the mechanism for one Workspace; this
//! crate guarantees the property that mechanism cannot: **at most one live
//! [`Workspace`] handle per Workspace root, across the whole application**
//! (TECH-DEBT-009).
//!
//! Why it matters more here than for Projects: opening a Workspace *writes* to
//! it — it records the new session as running so that a later crash can be
//! detected. Two handles on one root would overwrite each other's marker and
//! checkpoint the same section files, so a clean shutdown of one would hide a
//! crash of the other. All opening therefore goes through
//! [`WorkspaceManager::open`], which hands out clones of one shared
//! [`WorkspaceHandle`].
//!
//! # Several Workspaces at once
//!
//! FR-004: any number of *different* Workspaces may be open together, each
//! fully independent (`02` §20). They share nothing but Infrastructure.
//!
//! # Closing
//!
//! Closing a Workspace is asynchronous (it writes the clean-shutdown marker),
//! so it cannot hang off `Drop`. [`WorkspaceManager::release`] does it
//! explicitly when the **last** holder gives a handle back. A Workspace that is
//! dropped without a release is reported as crashed at the next open — the safe
//! direction to be wrong in.
//!
//! # What this crate does not do
//!
//! * It does not open Projects. Which Projects a Workspace references is
//!   recorded in the Workspace; opening one is the [`ProjectSystem`]'s job, and
//!   verifying it (and reporting any damage) happens when it is opened, not
//!   eagerly for every Project at Workspace open (PRJ-LAW-034).
//! * It does not own a `SettingsResolver`. A resolver answers for exactly one
//!   Workspace, so each open Workspace needs its own, built by the caller from
//!   the shared declarations and Global layer. This crate only bridges the
//!   Workspace layer to and from its persisted form — see
//!   [`WorkspaceHandle::load_settings_layer`].
//!
//! [`ProjectSystem`]: https://docs.rs/dataforge-project-system

mod settings;
mod summary;

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use dataforge_workspace_service::{CoreError, Workspace, WorkspaceService};
use tokio::sync::{Mutex, OnceCell, RwLock, RwLockReadGuard, RwLockWriteGuard};

pub use settings::SETTINGS_SCHEMA_VERSION;
pub use summary::{RecoveredSection, RecoverySummary};

/// Test-only instrumentation: counts live Workspaces so tests can assert the
/// single-handle invariant directly instead of inferring it.
#[cfg(test)]
mod probe {
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
    use std::sync::Arc;

    #[derive(Default)]
    pub(crate) struct Counters {
        pub(crate) live: AtomicUsize,
        pub(crate) high_water: AtomicUsize,
        /// Simulates a Workspace that takes a while to tear down, so a test
        /// can tell whether teardown overlaps a replacement.
        pub(crate) drop_delay_ms: AtomicU64,
    }

    pub(crate) struct Live(Arc<Counters>);

    impl Live {
        pub(crate) fn new(counters: &Arc<Counters>) -> Self {
            let now = counters.live.fetch_add(1, Ordering::SeqCst) + 1;
            counters.high_water.fetch_max(now, Ordering::SeqCst);
            Self(Arc::clone(counters))
        }
    }

    impl Drop for Live {
        fn drop(&mut self) {
            let delay = self.0.drop_delay_ms.load(Ordering::SeqCst);
            if delay > 0 {
                std::thread::sleep(std::time::Duration::from_millis(delay));
            }
            self.0.live.fetch_sub(1, Ordering::SeqCst);
        }
    }
}

/// What can go wrong operating on Workspaces through the manager.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum WorkspaceManagerError {
    /// The underlying Workspace operation failed; see the wrapped error.
    #[error(transparent)]
    Workspace(#[from] CoreError),
    /// The Workspace root could not be resolved (it does not exist, or is not
    /// accessible). Only the error *kind* is reported, never the path.
    #[error("the workspace path could not be resolved: {0}")]
    PathUnresolvable(std::io::ErrorKind),
    /// A new Workspace was created where a live handle is still registered (the
    /// old root was deleted while open, then recreated). The new Workspace
    /// exists on disk but is **not** registered; release the old handle, then
    /// open it.
    #[error("a workspace handle for this location is still registered; release it, then open the new workspace")]
    AlreadyRegistered,
    /// The persisted Workspace settings were written by a schema this build
    /// does not understand. They are left untouched.
    #[error(
        "workspace settings use schema version {found}, but this build reads version {supported}"
    )]
    SettingsSchemaUnsupported {
        /// The version this build reads.
        supported: u32,
        /// The version found on disk.
        found: u32,
    },
}

/// How the clean-shutdown marker fared when a Workspace was closed.
#[derive(Debug)]
#[non_exhaustive]
pub enum CloseOutcome {
    /// Closed, and the clean-shutdown marker was written.
    Clean,
    /// Closed, but the marker could not be written, so the next open will
    /// report the session as crashed. Nothing else is lost.
    MarkerNotWritten(CoreError),
    /// Defensive: something outside the registry still referenced the
    /// Workspace, so it was dropped without a marker (also reported as crashed
    /// at the next open). Unreachable while every holder goes through
    /// [`WorkspaceManager`].
    StillReferenced,
}

/// The outcome of [`WorkspaceManager::release`].
#[derive(Debug)]
#[non_exhaustive]
pub enum Release {
    /// That was the last holder: the Workspace is closed.
    Closed(CloseOutcome),
    /// Other holders remain, so the Workspace stays open for them.
    StillOpen {
        /// How many other holders there are.
        holders: usize,
    },
    /// The handle does not belong to this manager (or was already closed).
    /// Nothing changed.
    NotRegistered,
}

struct Slot {
    workspace: RwLock<Workspace>,
    #[cfg(test)]
    _live: probe::Live,
}

/// A shared handle to one open Workspace. Cloning shares the same Workspace;
/// give handles back with [`WorkspaceManager::release`] when finished.
#[derive(Clone)]
pub struct WorkspaceHandle {
    slot: Arc<Slot>,
}

impl WorkspaceHandle {
    /// Shared read access. Any number of readers may hold this at once.
    pub async fn read(&self) -> RwLockReadGuard<'_, Workspace> {
        self.slot.workspace.read().await
    }

    /// Exclusive access, needed to add or remove Projects and to checkpoint
    /// sections.
    pub async fn write(&self) -> RwLockWriteGuard<'_, Workspace> {
        self.slot.workspace.write().await
    }

    /// `true` if both handles refer to the same open Workspace.
    #[must_use]
    pub fn same_as(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.slot, &other.slot)
    }
}

impl fmt::Debug for WorkspaceHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Never locks, so it is safe to print while a writer holds the Workspace.
        f.debug_struct("WorkspaceHandle")
            .field("holders", &Arc::strong_count(&self.slot))
            .finish_non_exhaustive()
    }
}

type Registry = BTreeMap<PathBuf, Arc<OnceCell<WorkspaceHandle>>>;

struct Inner {
    service: WorkspaceService,
    registry: Mutex<Registry>,
    #[cfg(test)]
    counters: Arc<probe::Counters>,
}

impl Inner {
    fn wrap(&self, workspace: Workspace) -> WorkspaceHandle {
        WorkspaceHandle {
            slot: Arc::new(Slot {
                workspace: RwLock::new(workspace),
                #[cfg(test)]
                _live: probe::Live::new(&self.counters),
            }),
        }
    }
}

/// Owns the open Workspaces. Cheap to clone; clones share one registry.
#[derive(Clone)]
pub struct WorkspaceManager {
    inner: Arc<Inner>,
}

impl Default for WorkspaceManager {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for WorkspaceManager {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WorkspaceManager").finish_non_exhaustive()
    }
}

impl WorkspaceManager {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Inner {
                service: WorkspaceService::new(),
                registry: Mutex::new(BTreeMap::new()),
                #[cfg(test)]
                counters: Arc::default(),
            }),
        }
    }

    /// Opens the Workspace at `root`, or returns the handle if it is already
    /// open. Opening starts a new session; how the previous one ended is
    /// available from [`Workspace::previous_session`] and
    /// [`WorkspaceHandle::recovery_summary`].
    ///
    /// # Errors
    /// [`WorkspaceManagerError::PathUnresolvable`] if the path cannot be
    /// resolved; [`WorkspaceManagerError::Workspace`] if
    /// `WorkspaceService::open` fails (for example the manifest is damaged). A
    /// failed open registers nothing, so it can simply be retried.
    pub async fn open(
        &self,
        root: impl AsRef<Path>,
    ) -> Result<WorkspaceHandle, WorkspaceManagerError> {
        let key = canonical_key(root.as_ref()).await?;
        // Concurrent callers for one root share a single cell, so exactly one
        // of them performs the open and the rest wait for it.
        let cell = {
            let mut registry = self.inner.registry.lock().await;
            Arc::clone(registry.entry(key.clone()).or_default())
        };
        let opened = cell
            .get_or_try_init(|| async {
                let workspace = self.inner.service.open(&key).await?;
                Ok::<_, WorkspaceManagerError>(self.inner.wrap(workspace))
            })
            .await
            .cloned();
        drop(cell); // so `forget_unopened` sees the true holder count
        if opened.is_err() {
            self.forget_unopened(&key).await;
        }
        opened
    }

    /// Creates a new Workspace at `root` and registers it as open.
    ///
    /// # Errors
    /// [`WorkspaceManagerError::Workspace`] if creation fails (for example a
    /// Workspace already exists there); [`WorkspaceManagerError::AlreadyRegistered`]
    /// in the rare stale-registration case described on that variant.
    pub async fn create(
        &self,
        root: impl AsRef<Path>,
    ) -> Result<WorkspaceHandle, WorkspaceManagerError> {
        let root = root.as_ref();
        let workspace = self.inner.service.create(root).await?;
        let key = canonical_key(root).await?;
        let handle = self.inner.wrap(workspace);

        let mut registry = self.inner.registry.lock().await;
        if registry
            .get(&key)
            .is_some_and(|cell| cell.get().is_some() || Arc::strong_count(cell) > 1)
        {
            return Err(WorkspaceManagerError::AlreadyRegistered);
        }
        registry.insert(key, Arc::new(OnceCell::new_with(Some(handle.clone()))));
        Ok(handle)
    }

    /// Gives a handle back. If this was the last holder the Workspace is closed
    /// (writing the clean-shutdown marker); otherwise it stays open for the
    /// others.
    pub async fn release(&self, handle: WorkspaceHandle) -> Release {
        let mut registry = self.inner.registry.lock().await;
        let Some(key) = registry
            .iter()
            .find(|(_, cell)| cell.get().is_some_and(|h| h.same_as(&handle)))
            .map(|(key, _)| key.clone())
        else {
            return Release::NotRegistered;
        };
        let Some(cell) = registry.get(&key) else {
            return Release::NotRegistered;
        };
        // Holders of the Workspace besides the registry's own clone and the one
        // being released, plus callers mid-`open` that already hold the cell.
        // Every increment of either count happens either under this lock or
        // from a holder who is itself counted, so the sum is exact.
        let others = Arc::strong_count(&handle.slot).saturating_sub(2)
            + Arc::strong_count(cell).saturating_sub(1);
        if others > 0 {
            return Release::StillOpen { holders: others };
        }
        // Dropping the removed cell drops the registry's clone of the handle.
        drop(registry.remove(&key));
        // The lock is deliberately held across the close: a concurrent `open`
        // of this root must not read the manifest before the clean-shutdown
        // marker is written (it would report a crash that did not happen), and
        // must not build its replacement while the old Workspace still exists.
        Release::Closed(close_slot(handle.slot).await)
    }

    /// How many Workspaces are currently open.
    pub async fn open_count(&self) -> usize {
        let registry = self.inner.registry.lock().await;
        registry
            .values()
            .filter(|cell| cell.get().is_some())
            .count()
    }

    /// Whether the Workspace at `root` is currently open.
    ///
    /// # Errors
    /// [`WorkspaceManagerError::PathUnresolvable`] if the path cannot be resolved.
    pub async fn is_open(&self, root: impl AsRef<Path>) -> Result<bool, WorkspaceManagerError> {
        let key = canonical_key(root.as_ref()).await?;
        let registry = self.inner.registry.lock().await;
        Ok(registry.get(&key).is_some_and(|cell| cell.get().is_some()))
    }

    /// Removes a registry entry whose open failed, unless someone else is
    /// still waiting on it.
    async fn forget_unopened(&self, key: &Path) {
        let mut registry = self.inner.registry.lock().await;
        if registry
            .get(key)
            .is_some_and(|cell| cell.get().is_none() && Arc::strong_count(cell) == 1)
        {
            registry.remove(key);
        }
    }
}

/// Closes the Workspace inside a slot nobody else references.
async fn close_slot(slot: Arc<Slot>) -> CloseOutcome {
    match Arc::try_unwrap(slot) {
        // `slot`'s remaining fields (the test probe) drop at the end of this
        // arm, i.e. after the close has finished.
        Ok(slot) => match slot.workspace.into_inner().close().await {
            Ok(()) => CloseOutcome::Clean,
            Err(e) => CloseOutcome::MarkerNotWritten(e),
        },
        Err(_still_shared) => CloseOutcome::StillReferenced,
    }
}

async fn canonical_key(root: &Path) -> Result<PathBuf, WorkspaceManagerError> {
    tokio::fs::canonicalize(root)
        .await
        .map_err(|e| WorkspaceManagerError::PathUnresolvable(e.kind()))
}

#[cfg(test)]
mod tests;
