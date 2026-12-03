//! # DataForge Project System
//!
//! The Application-layer owner of *open Projects* (`docs/02_ARCHITECTURE.md`
//! §19). `ProjectService` provides the mechanism for one Project; this crate
//! guarantees the property that mechanism cannot: **at most one live
//! [`Project`] handle per Bundle, across the whole application**.
//!
//! Why it matters: each handle tracks the Bundle's HEAD Snapshot in memory,
//! and the Core's conflict detection is per handle. Two handles on one Bundle
//! would both succeed and fork its history (TECH-DEBT-009). Rather than hope
//! every caller is careful, all opening goes through [`ProjectSystem::open`],
//! which hands out clones of one shared [`ProjectHandle`].
//!
//! # Sharing and release
//!
//! A Project may legitimately be used by several callers at once — two
//! Workspaces can reference the same Bundle. Handles are therefore reference
//! counted: [`ProjectSystem::release`] gives a handle back, and the Project is
//! closed only when the *last* holder releases it. A caller can never keep
//! using a closed Project, because releasing consumes its handle.
//!
//! # Identity
//!
//! Bundles are keyed by their canonical path, so a symlink and the real
//! directory resolve to the same Project.
//!
//! # Concurrency
//!
//! Concurrent opens of the same Bundle share one open; opens of different
//! Bundles proceed in parallel. Inside a handle, readers run concurrently and a
//! writer ([`Project::save`]) is exclusive.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use dataforge_project_service::{CoreError, PortabilityClass, Project, ProjectService};
use tokio::sync::{Mutex, OnceCell, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// Test-only instrumentation: counts live handles so the stress test can
/// assert the single-handle invariant directly instead of inferring it.
#[cfg(test)]
mod probe {
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
    use std::sync::Arc;

    #[derive(Default)]
    pub(crate) struct Counters {
        pub(crate) live: AtomicUsize,
        pub(crate) high_water: AtomicUsize,
        /// Simulates a Project that takes a while to tear down (e.g. to
        /// flush), so a test can tell whether teardown overlaps a replacement.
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

/// What can go wrong operating on Projects through the Project System.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ProjectSystemError {
    /// The underlying Project operation failed; see the wrapped error.
    #[error(transparent)]
    Project(#[from] CoreError),
    /// The Bundle path could not be resolved (it does not exist, or is not
    /// accessible). Only the error *kind* is reported, never the path.
    #[error("the project path could not be resolved: {0}")]
    PathUnresolvable(std::io::ErrorKind),
    /// A new Project was created at a location where a live handle is still
    /// registered (the old Bundle was deleted while open, then recreated). The
    /// new Bundle exists on disk but is **not** registered; release the old
    /// handle, then open it.
    #[error("a project handle for this location is still registered; release it, then open the new project")]
    AlreadyRegistered,
}

/// The outcome of [`ProjectSystem::release`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Release {
    /// That was the last holder: the Project is closed.
    Closed,
    /// Other holders remain, so the Project stays open for them.
    StillOpen {
        /// How many other holders there are.
        holders: usize,
    },
    /// The handle does not belong to this Project System (or was already
    /// closed). Nothing changed.
    NotRegistered,
}

struct Slot {
    project: RwLock<Project>,
    #[cfg(test)]
    _live: probe::Live,
}

/// A shared handle to one open Project. Cloning shares the same Project; give
/// handles back with [`ProjectSystem::release`] when finished.
#[derive(Clone)]
pub struct ProjectHandle {
    slot: Arc<Slot>,
}

impl ProjectHandle {
    /// Shared read access to the Project. Any number of readers may hold this
    /// at once.
    pub async fn read(&self) -> RwLockReadGuard<'_, Project> {
        self.slot.project.read().await
    }

    /// Exclusive access, needed for [`Project::save`].
    pub async fn write(&self) -> RwLockWriteGuard<'_, Project> {
        self.slot.project.write().await
    }

    /// `true` if both handles refer to the same open Project.
    #[must_use]
    pub fn same_as(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.slot, &other.slot)
    }
}

impl fmt::Debug for ProjectHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Never locks, so it is safe to print while a writer holds the Project.
        f.debug_struct("ProjectHandle")
            .field("holders", &Arc::strong_count(&self.slot))
            .finish_non_exhaustive()
    }
}

type Registry = BTreeMap<PathBuf, Arc<OnceCell<ProjectHandle>>>;

struct Inner {
    service: ProjectService,
    registry: Mutex<Registry>,
    #[cfg(test)]
    counters: Arc<probe::Counters>,
}

impl Inner {
    fn wrap(&self, project: Project) -> ProjectHandle {
        ProjectHandle {
            slot: Arc::new(Slot {
                project: RwLock::new(project),
                #[cfg(test)]
                _live: probe::Live::new(&self.counters),
            }),
        }
    }
}

/// The application's registry of open Projects. Cheap to clone; all clones
/// share one registry.
///
/// # Examples
///
/// ```
/// use dataforge_project_system::{ProjectSystem, Release};
/// use dataforge_project_service::PortabilityClass;
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let dir = tempfile::tempdir()?;
/// let bundle = dir.path().join("demo.dfproject");
/// let projects = ProjectSystem::new();
///
/// let a = projects.create(&bundle, PortabilityClass::SelfContained).await?;
/// let b = projects.open(&bundle).await?; // the same Project, not a second one
/// assert!(a.same_as(&b));
///
/// assert!(matches!(projects.release(a).await, Release::StillOpen { holders: 1 }));
/// assert_eq!(projects.release(b).await, Release::Closed);
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct ProjectSystem {
    inner: Arc<Inner>,
}

impl Default for ProjectSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for ProjectSystem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProjectSystem").finish_non_exhaustive()
    }
}

impl ProjectSystem {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Inner {
                service: ProjectService::new(),
                registry: Mutex::new(BTreeMap::new()),
                #[cfg(test)]
                counters: Arc::default(),
            }),
        }
    }

    /// Opens the Project at `bundle_dir`, or returns the handle if it is
    /// already open. The Project is verified when first opened; a damaged one
    /// opens read-only (see [`Project::integrity`]).
    ///
    /// # Errors
    /// [`ProjectSystemError::PathUnresolvable`] if the path cannot be resolved;
    /// [`ProjectSystemError::Project`] if `ProjectService::open` fails. A
    /// failed open registers nothing, so it can simply be retried.
    pub async fn open(
        &self,
        bundle_dir: impl AsRef<Path>,
    ) -> Result<ProjectHandle, ProjectSystemError> {
        let key = canonical_key(bundle_dir.as_ref()).await?;
        // Concurrent callers for one Bundle share a single cell, so exactly one
        // of them performs the open and the rest wait for it.
        let cell = {
            let mut registry = self.inner.registry.lock().await;
            Arc::clone(registry.entry(key.clone()).or_default())
        };
        let opened = cell
            .get_or_try_init(|| async {
                let project = self.inner.service.open(&key).await?;
                Ok::<_, ProjectSystemError>(self.inner.wrap(project))
            })
            .await
            .cloned();
        drop(cell); // so `forget_unopened` sees the true holder count
        if opened.is_err() {
            self.forget_unopened(&key).await;
        }
        opened
    }

    /// Creates a new Project Bundle and registers it as open.
    ///
    /// # Errors
    /// [`ProjectSystemError::Project`] if creation fails (for example the
    /// directory is not empty); [`ProjectSystemError::AlreadyRegistered`] in the
    /// rare stale-registration case described on that variant.
    pub async fn create(
        &self,
        bundle_dir: impl AsRef<Path>,
        portability: PortabilityClass,
    ) -> Result<ProjectHandle, ProjectSystemError> {
        let dir = bundle_dir.as_ref();
        let project = self.inner.service.create(dir, portability).await?;
        let key = canonical_key(dir).await?;
        let handle = self.inner.wrap(project);

        let mut registry = self.inner.registry.lock().await;
        if registry
            .get(&key)
            .is_some_and(|cell| cell.get().is_some() || Arc::strong_count(cell) > 1)
        {
            return Err(ProjectSystemError::AlreadyRegistered);
        }
        registry.insert(key, Arc::new(OnceCell::new_with(Some(handle.clone()))));
        Ok(handle)
    }

    /// Gives a handle back. The Project is closed if this was the last
    /// holder; otherwise it stays open for the others.
    pub async fn release(&self, handle: ProjectHandle) -> Release {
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
        // Holders of the Project besides the registry's own clone and the one
        // being released, plus callers mid-`open` that already hold the cell.
        // Every increment of either count happens either under this lock or
        // from a holder who is itself counted, so the sum is exact.
        let others = Arc::strong_count(&handle.slot).saturating_sub(2)
            + Arc::strong_count(cell).saturating_sub(1);
        if others > 0 {
            return Release::StillOpen { holders: others };
        }
        registry.remove(&key);
        // Drop the Project *before* the lock is released, so a concurrent
        // `open` can only build its replacement once the old one is gone: two
        // live Projects for one Bundle never coexist, not even briefly.
        drop(handle);
        Release::Closed
    }

    /// How many Projects are currently open.
    pub async fn open_count(&self) -> usize {
        let registry = self.inner.registry.lock().await;
        registry
            .values()
            .filter(|cell| cell.get().is_some())
            .count()
    }

    /// Whether the Project at `bundle_dir` is currently open.
    ///
    /// # Errors
    /// [`ProjectSystemError::PathUnresolvable`] if the path cannot be resolved.
    pub async fn is_open(&self, bundle_dir: impl AsRef<Path>) -> Result<bool, ProjectSystemError> {
        let key = canonical_key(bundle_dir.as_ref()).await?;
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

async fn canonical_key(dir: &Path) -> Result<PathBuf, ProjectSystemError> {
    tokio::fs::canonicalize(dir)
        .await
        .map_err(|e| ProjectSystemError::PathUnresolvable(e.kind()))
}

#[cfg(test)]
mod tests;
