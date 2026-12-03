//! [`WorkspaceService`] and the [`Workspace`] handle.
//!
//! # On-disk layout
//!
//! ```text
//! <workspace root>/            any directory; may already hold projects and files
//! └── .dataforge/
//!     ├── workspace.manifest   identity, project list, shutdown marker   (sealed)
//!     ├── settings.json        Workspace-scoped settings (opaque here)   (sealed)
//!     └── sessions/
//!         └── <section>.json   one checkpointed piece of UI state each   (sealed)
//! ```
//!
//! Everything is written through `dataforge_storage::sealed`: self-validating
//! (schema version + digest) and published atomically, so a crash mid-write
//! leaves the previous file whole. Nothing persisted contains an absolute
//! path (PRJ-LAW-011).
//!
//! # Session lifecycle and crash detection
//!
//! [`WorkspaceService::open`] starts a new *session*: it records an
//! "in progress" marker in the manifest, and reports how the previous one
//! ended ([`PreviousSession`]). [`Workspace::close`] records an orderly
//! shutdown. **Dropping a `Workspace` without closing it is, by design, an
//! unclean shutdown** — that is exactly what a crash looks like from the
//! outside, which is what `docs/02_ARCHITECTURE.md` §39 relies on.
//!
//! # Concurrency
//!
//! No cross-process lock exists yet, so a second *live* instance opening the
//! same Workspace is indistinguishable from a crash and would report
//! [`PreviousSession::Crashed`] — see `DECISION_LOG.md` TECH-DEBT-009. The
//! Kernel is expected to hold one handle per Workspace.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use dataforge_common::UtcTimestamp;
use dataforge_data_model::error::{
    BugId, CompatibilityIssue, Conflict, IntegrityViolation, StorageError, ValidationError,
};
use dataforge_data_model::CoreError;
use dataforge_storage::sealed;
use uuid::Uuid;

use crate::manifest::{
    PreviousSession, SessionId, ShutdownState, WorkspaceId, WorkspaceManifest,
    MANIFEST_SCHEMA_VERSION, WORKSPACE_FORMAT,
};
use crate::project_ref::ProjectRef;
use crate::section::{validate_section_name, RestoreIssue, SectionPayload, SectionRecord};

const STATE_DIR: &str = ".dataforge";
const MANIFEST_FILE: &str = "workspace.manifest";
const SESSIONS_DIR: &str = "sessions";
const SECTION_SUFFIX: &str = ".json";
/// Workspace-scoped settings. Deliberately **outside** `sessions/`: settings
/// are configuration, not transient interface state (PRJ-LAW-018), so
/// discarding the sessions directory must never lose them.
const SETTINGS_FILE: &str = "settings.json";

/// Stable identifier for "serializing our own manifest/section failed" —
/// impossible for these types, but must not panic if it somehow happens
/// (CORE-LAW-017). Workspace-service series `0xd47a_f0c9_02xx`.
const BUG_ENCODE: u128 = 0xd47a_f0c9_0201;

fn internal_bug(code: u128) -> CoreError {
    CoreError::Internal {
        bug_id: BugId(Uuid::from_u128(code)),
    }
}

fn io_err(context: &str, e: &std::io::Error) -> CoreError {
    // Only the error *kind*: `io::Error` text can embed OS paths, which the
    // redaction rules (SEC-LAW-024) keep out of every error.
    match e.kind() {
        ErrorKind::NotFound => StorageError::NotFound {
            resource: context.to_owned(),
        },
        ErrorKind::PermissionDenied => StorageError::PermissionDenied,
        kind => StorageError::Io {
            reason: format!("{context}: {kind}"),
        },
    }
    .into()
}

fn not_a_workspace() -> CoreError {
    ValidationError::new("the path is not a DataForge workspace").into()
}

/// The Workspace-scoped settings as stored: opaque to this crate, which only
/// guarantees they are sealed (integrity-checked) and published atomically.
/// Interpreting them is the Settings System's job.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SettingsDocument {
    /// The writer's schema version for `value`.
    pub schema_version: u32,
    /// The settings content.
    pub value: serde_json::Value,
}

/// Creates and opens Workspaces.
///
/// Stateless: every [`Workspace`] is an independent instance
/// (`docs/02_ARCHITECTURE.md` §20 "Multi-Workspace"); nothing is shared
/// between them. Like `ProjectService`, a concrete type rather than a trait
/// until a second implementation exists (CODE-ANTI-019).
///
/// # Examples
///
/// ```
/// use dataforge_workspace_service::{PreviousSession, WorkspaceService};
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let dir = tempfile::tempdir()?;
/// let service = WorkspaceService::new();
///
/// let mut ws = service.create(dir.path()).await?;
/// ws.add_project("team/analysis.dfproject").await?;
/// ws.checkpoint("layout", 1, serde_json::json!({ "sidebar": 280 })).await?;
/// ws.close().await?; // orderly shutdown
///
/// let ws = service.open(dir.path()).await?;
/// assert_eq!(*ws.previous_session(), PreviousSession::Clean);
/// assert_eq!(ws.projects()[0].as_str(), "team/analysis.dfproject");
/// assert_eq!(ws.section("layout").map(|s| &s.value["sidebar"]), Some(&serde_json::json!(280)));
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct WorkspaceService;

impl WorkspaceService {
    /// Creates the service.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Creates a Workspace rooted at `root` and starts its first session.
    ///
    /// `root` may be missing (it and its parents are created) or an existing
    /// directory — **of any contents**: a Workspace is a folder the user
    /// already works in, so unlike a Project Bundle it need not be empty.
    /// Only the `.dataforge` state directory must not exist. A failed create
    /// removes what it made.
    ///
    /// # Errors
    /// - [`CoreError::Validation`] if `root` exists and is not a directory,
    ///   or a Workspace already exists there (never overwritten).
    /// - [`CoreError::Storage`] on I/O failure.
    pub async fn create(&self, root: impl AsRef<Path>) -> Result<Workspace, CoreError> {
        Workspace::create_inner(root.as_ref(), false).await
    }

    /// Opens an existing Workspace and starts a new session, restoring the
    /// previous session's checkpointed state.
    ///
    /// Problems restoring saved interface state — a damaged or unreadable
    /// *section*, even an unreadable sessions directory — never prevent opening:
    /// they are listed in [`Workspace::restore_issues`]. A damaged *manifest*
    /// does, since the Workspace's identity and project list cannot then be
    /// trusted.
    ///
    /// # Errors
    /// - [`CoreError::Storage`] (`NotFound`) if `root` does not exist.
    /// - [`CoreError::Validation`] if it is not a DataForge Workspace.
    /// - [`CoreError::Integrity`] if the manifest fails its integrity check or
    ///   is malformed.
    /// - [`CoreError::Compatibility`] if the manifest is from a newer build.
    pub async fn open(&self, root: impl AsRef<Path>) -> Result<Workspace, CoreError> {
        Workspace::open_inner(root.as_ref()).await
    }
}

/// An open Workspace, in one session. See the module docs for the lifecycle;
/// call [`close`](Self::close) to end the session in an orderly way.
pub struct Workspace {
    root: PathBuf,
    manifest: WorkspaceManifest,
    session_id: SessionId,
    previous: PreviousSession,
    sections: BTreeMap<String, SectionRecord>,
    issues: Vec<RestoreIssue>,
}

impl fmt::Debug for Workspace {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Counts only: section values are interface state the writers own.
        f.debug_struct("Workspace")
            .field("id", &self.manifest.workspace_id)
            .field("session", &self.session_id)
            .field("projects", &self.manifest.projects.len())
            .field("sections", &self.sections.len())
            .finish_non_exhaustive()
    }
}

impl Workspace {
    /// The Workspace's stable identity.
    #[must_use]
    pub fn id(&self) -> WorkspaceId {
        self.manifest.workspace_id
    }

    /// When the Workspace was created.
    #[must_use]
    pub fn created_at(&self) -> UtcTimestamp {
        self.manifest.created_at
    }

    /// The directory the Workspace is rooted at.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// This session's id.
    #[must_use]
    pub fn session_id(&self) -> SessionId {
        self.session_id
    }

    /// How the session before this one ended.
    #[must_use]
    pub fn previous_session(&self) -> &PreviousSession {
        &self.previous
    }

    /// The Projects in this Workspace, in the order they were added.
    #[must_use]
    pub fn projects(&self) -> &[ProjectRef] {
        &self.manifest.projects
    }

    /// The native path of `project` on this machine.
    #[must_use]
    pub fn project_path(&self, project: &ProjectRef) -> PathBuf {
        project.resolve(&self.root)
    }

    /// Registers a Project Bundle with this Workspace.
    ///
    /// `path` is relative to the root, or absolute and inside it. Adding a
    /// Project that is already registered is a no-op returning its existing
    /// reference. The manifest is rewritten atomically; on failure this handle
    /// is unchanged.
    ///
    /// # Errors
    /// [`CoreError::Validation`] if `path` is outside the root (absolute), not
    /// UTF-8, or not a canonical reference; [`CoreError::Storage`] on I/O
    /// failure.
    /// [`CoreError::Conflict`] if the folder now holds a different Workspace.
    pub async fn add_project(&mut self, path: impl AsRef<Path>) -> Result<ProjectRef, CoreError> {
        let project = ProjectRef::from_path(path.as_ref(), &self.root)?;
        if self.manifest.projects.contains(&project) {
            return Ok(project);
        }
        let mut next = self.manifest.clone();
        next.projects.push(project.clone());
        self.rewrite_manifest(&next).await?;
        self.manifest = next;
        Ok(project)
    }

    /// Unregisters a Project. The Bundle on disk is never touched. Returns
    /// whether it was registered.
    ///
    /// # Errors
    /// [`CoreError::Storage`] on I/O failure, or [`CoreError::Conflict`] if the
    /// folder now holds a different Workspace; the handle is then unchanged.
    pub async fn remove_project(&mut self, project: &ProjectRef) -> Result<bool, CoreError> {
        let Some(position) = self.manifest.projects.iter().position(|p| p == project) else {
            return Ok(false);
        };
        let mut next = self.manifest.clone();
        next.projects.remove(position);
        self.rewrite_manifest(&next).await?;
        self.manifest = next;
        Ok(true)
    }

    /// The current content of one section, if it has been checkpointed (in
    /// this session or restored from an earlier one).
    #[must_use]
    pub fn section(&self, name: &str) -> Option<&SectionRecord> {
        self.sections.get(name)
    }

    /// Every section, in name order.
    pub fn sections(&self) -> impl Iterator<Item = (&str, &SectionRecord)> {
        self.sections.iter().map(|(name, rec)| (name.as_str(), rec))
    }

    /// Sections that could not be restored when the Workspace opened.
    #[must_use]
    pub fn restore_issues(&self) -> &[RestoreIssue] {
        &self.issues
    }

    /// Durably records `value` as the new content of section `name`.
    ///
    /// Only this section's file is rewritten (atomically); every other
    /// section is untouched. The call returns once the checkpoint is on disk,
    /// and on failure the in-memory section keeps its previous content.
    /// Several sections are *not* checkpointed atomically together — interface
    /// state is advisory, and losing one section is acceptable where
    /// corrupting a Project would not be.
    ///
    /// `schema_version` is the *writer's* version of `value`'s shape.
    ///
    /// # Errors
    /// [`CoreError::Validation`] for an invalid section name;
    /// [`CoreError::Storage`] on I/O failure.
    pub async fn checkpoint(
        &mut self,
        section: &str,
        schema_version: u32,
        value: serde_json::Value,
    ) -> Result<(), CoreError> {
        validate_section_name(section)?;
        let dir = self.sessions_dir();
        tokio::fs::create_dir_all(&dir)
            .await
            .map_err(|e| io_err("creating sessions directory", &e))?;

        let record = SectionRecord {
            schema_version,
            saved_at: UtcTimestamp::now(),
            session_id: self.session_id,
            value,
        };
        let payload = serde_json::to_value(SectionPayload {
            session_id: record.session_id,
            saved_at: record.saved_at,
            value: record.value.clone(),
        })
        .map_err(|_| internal_bug(BUG_ENCODE))?;
        let path = dir.join(format!("{section}{SECTION_SUFFIX}"));
        sealed::write_file(&path, schema_version, payload).await?;

        self.sections.insert(section.to_owned(), record);
        Ok(())
    }

    /// Reads the Workspace-scoped settings document, if one has been saved.
    ///
    /// # Errors
    /// [`CoreError::Integrity`] if the file fails its integrity check — the
    /// caller decides what to do (it is **not** repaired or overwritten here);
    /// [`CoreError::Storage`] on I/O failure.
    pub async fn load_settings(&self) -> Result<Option<SettingsDocument>, CoreError> {
        let path = self.state_dir().join(SETTINGS_FILE);
        match sealed::read_file(&path).await {
            Ok(file) => {
                file.verify("settings")?;
                Ok(Some(SettingsDocument {
                    schema_version: file.schema_version,
                    value: file.payload,
                }))
            }
            Err(CoreError::Storage(StorageError::NotFound { .. })) => Ok(None),
            Err(e) => Err(e),
        }
    }

    /// Durably replaces the Workspace-scoped settings document.
    ///
    /// # Errors
    /// [`CoreError::Storage`] on I/O failure; the previous document is then
    /// untouched.
    pub async fn save_settings(
        &self,
        schema_version: u32,
        value: serde_json::Value,
    ) -> Result<(), CoreError> {
        sealed::write_file(&self.state_dir().join(SETTINGS_FILE), schema_version, value).await
    }

    /// Ends the session in an orderly way, so the next open reports
    /// [`PreviousSession::Clean`].
    ///
    /// Every checkpoint is already durable, so there is nothing to flush; this
    /// records the shutdown marker. If it fails the marker stays "in
    /// progress" and the next open conservatively reports a crash.
    ///
    /// # Errors
    /// [`CoreError::Storage`] on I/O failure; [`CoreError::Conflict`] if the
    /// folder now holds a *different* Workspace (it is left untouched);
    /// [`CoreError::Integrity`] if the manifest on disk is damaged (it is left
    /// untouched too). In every case the marker stays "in progress".
    pub async fn close(self) -> Result<(), CoreError> {
        let mut next = self.manifest.clone();
        next.shutdown = ShutdownState::Clean;
        self.rewrite_manifest(&next).await
    }

    /// Rewrites this Workspace's manifest from `next`.
    ///
    /// The manifest is written from an in-memory copy, so doing it blindly
    /// would stamp this Workspace's identity and Project list over a
    /// *different* Workspace if the folder was deleted and recreated while this
    /// handle was open. The file on disk is therefore checked first and left
    /// alone unless it is still this Workspace's. One that cannot be read or
    /// verified is also left alone: an integrity failure is reported, never
    /// "repaired" from memory.
    ///
    /// (Another *process* changing the file between this check and the write is
    /// a separate hazard, closed by the OS-level writer lock planned under
    /// TECH-DEBT-009.)
    async fn rewrite_manifest(&self, next: &WorkspaceManifest) -> Result<(), CoreError> {
        let on_disk = read_manifest(&self.manifest_path()).await?;
        if on_disk.workspace_id != self.manifest.workspace_id {
            return Err(Conflict::new(
                Some(self.manifest.workspace_id.to_string()),
                Some(on_disk.workspace_id.to_string()),
            )
            .into());
        }
        write_manifest(&self.manifest_path(), next).await
    }

    fn state_dir(&self) -> PathBuf {
        self.root.join(STATE_DIR)
    }

    fn manifest_path(&self) -> PathBuf {
        self.state_dir().join(MANIFEST_FILE)
    }

    fn sessions_dir(&self) -> PathBuf {
        self.state_dir().join(SESSIONS_DIR)
    }

    /// `fail_before_manifest` is a test seam: it forces a failure after the
    /// state directory exists, to exercise cleanup. Production passes `false`.
    pub(crate) async fn create_inner(
        root: &Path,
        fail_before_manifest: bool,
    ) -> Result<Self, CoreError> {
        let created_root = match tokio::fs::metadata(root).await {
            Ok(m) if m.is_dir() => false,
            Ok(_) => {
                return Err(ValidationError::new(
                    "cannot create a workspace here: the path exists and is not a directory",
                )
                .into());
            }
            Err(e) if e.kind() == ErrorKind::NotFound => {
                tokio::fs::create_dir_all(root)
                    .await
                    .map_err(|e| io_err("creating workspace directory", &e))?;
                true
            }
            Err(e) => return Err(io_err("inspecting workspace directory", &e)),
        };

        // `create_dir` (not `create_dir_all`) fails with `AlreadyExists` if
        // anything is there, so existence-check and creation are one atomic
        // step: two simultaneous creates cannot both win.
        let state_dir = root.join(STATE_DIR);
        match tokio::fs::create_dir(&state_dir).await {
            Ok(()) => {}
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                return Err(
                    ValidationError::new("a DataForge workspace already exists here").into(),
                );
            }
            Err(e) => {
                cleanup_failed_create(root, created_root).await;
                return Err(io_err("creating workspace state directory", &e));
            }
        }

        match Self::init_new(root, &state_dir, fail_before_manifest).await {
            Ok(workspace) => Ok(workspace),
            Err(e) => {
                cleanup_failed_create(root, created_root).await;
                Err(e)
            }
        }
    }

    async fn init_new(
        root: &Path,
        state_dir: &Path,
        fail_before_manifest: bool,
    ) -> Result<Self, CoreError> {
        tokio::fs::create_dir(state_dir.join(SESSIONS_DIR))
            .await
            .map_err(|e| io_err("creating sessions directory", &e))?;
        if fail_before_manifest {
            return Err(StorageError::Io {
                reason: "injected test fault".to_owned(),
            }
            .into());
        }
        let session_id = SessionId::new();
        let manifest = WorkspaceManifest {
            format: WORKSPACE_FORMAT.to_owned(),
            workspace_id: WorkspaceId::new(),
            created_at: UtcTimestamp::now(),
            projects: Vec::new(),
            shutdown: ShutdownState::InProgress {
                session_id,
                started_at: UtcTimestamp::now(),
            },
        };
        write_manifest(&state_dir.join(MANIFEST_FILE), &manifest).await?;
        Ok(Self {
            root: root.to_path_buf(),
            manifest,
            session_id,
            previous: PreviousSession::FirstRun,
            sections: BTreeMap::new(),
            issues: Vec::new(),
        })
    }

    pub(crate) async fn open_inner(root: &Path) -> Result<Self, CoreError> {
        match tokio::fs::metadata(root).await {
            Ok(m) if m.is_dir() => {}
            Ok(_) => return Err(not_a_workspace()),
            Err(e) => return Err(io_err("workspace directory", &e)),
        }
        let state_dir = root.join(STATE_DIR);
        let manifest_path = state_dir.join(MANIFEST_FILE);
        match tokio::fs::metadata(&manifest_path).await {
            Ok(m) if m.is_file() => {}
            Ok(_) => return Err(not_a_workspace()),
            Err(e) if e.kind() == ErrorKind::NotFound => return Err(not_a_workspace()),
            Err(e) => return Err(io_err("inspecting workspace", &e)),
        }

        let mut manifest = read_manifest(&manifest_path).await?;
        let (sections, issues) = restore_sections(&state_dir.join(SESSIONS_DIR)).await?;

        let previous = match &manifest.shutdown {
            ShutdownState::Clean => PreviousSession::Clean,
            ShutdownState::InProgress {
                session_id,
                started_at,
            } => PreviousSession::Crashed {
                session_id: *session_id,
                started_at: *started_at,
            },
        };

        // Reads are done; only now record that a new session is underway, so a
        // failed open changes nothing on disk.
        let session_id = SessionId::new();
        manifest.shutdown = ShutdownState::InProgress {
            session_id,
            started_at: UtcTimestamp::now(),
        };
        write_manifest(&manifest_path, &manifest).await?;

        Ok(Self {
            root: root.to_path_buf(),
            manifest,
            session_id,
            previous,
            sections,
            issues,
        })
    }
}

/// Best-effort: a failure here must not mask the error that caused it.
async fn cleanup_failed_create(root: &Path, created_root: bool) {
    let target = if created_root {
        root.to_path_buf()
    } else {
        root.join(STATE_DIR)
    };
    let _ = tokio::fs::remove_dir_all(target).await;
}

async fn write_manifest(path: &Path, manifest: &WorkspaceManifest) -> Result<(), CoreError> {
    let payload = serde_json::to_value(manifest).map_err(|_| internal_bug(BUG_ENCODE))?;
    sealed::write_file(path, MANIFEST_SCHEMA_VERSION, payload).await
}

async fn read_manifest(path: &Path) -> Result<WorkspaceManifest, CoreError> {
    let file = sealed::read_file(path).await?;
    file.verify(MANIFEST_FILE)?;
    if file.schema_version > MANIFEST_SCHEMA_VERSION {
        return Err(CompatibilityIssue::new(format!(
            "workspace manifest schema v{} is newer than the supported v{MANIFEST_SCHEMA_VERSION}; upgrade DataForge to open this workspace",
            file.schema_version
        ))
        .into());
    }
    let manifest: WorkspaceManifest = serde_json::from_value(file.payload)
        .map_err(|e| IntegrityViolation::new(format!("workspace manifest is malformed: {e}")))?;
    if manifest.format != WORKSPACE_FORMAT {
        return Err(ValidationError::new("unrecognized workspace format").into());
    }
    let mut seen = BTreeSet::new();
    if !manifest.projects.iter().all(|p| seen.insert(p)) {
        return Err(
            IntegrityViolation::new("workspace manifest lists the same project twice").into(),
        );
    }
    Ok(manifest)
}

type Restored = (BTreeMap<String, SectionRecord>, Vec<RestoreIssue>);

/// Loads every well-formed section file.
///
/// Interface state is advisory, so **nothing here is fatal**: a section that
/// fails verification or cannot be read becomes a [`RestoreIssue`] and the
/// Workspace opens without it. Only *regular files* are considered — a
/// directory or symlink in this folder is not ours, and a symlink in
/// particular is never followed (it could point anywhere). Other non-section
/// files (wrong suffix, invalid section name, leftover temp files from an
/// interrupted write) are ignored.
async fn restore_sections(dir: &Path) -> Result<Restored, CoreError> {
    let mut sections = BTreeMap::new();
    let mut issues = Vec::new();

    let mut entries = match tokio::fs::read_dir(dir).await {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok((sections, issues)),
        Err(e) => {
            issues.push(RestoreIssue::SessionStateUnavailable {
                reason: io_err("reading sessions directory", &e).to_string(),
            });
            return Ok((sections, issues));
        }
    };
    let mut names = Vec::new();
    loop {
        let entry = match entries.next_entry().await {
            Ok(Some(entry)) => entry,
            Ok(None) => break,
            Err(e) => {
                issues.push(RestoreIssue::SessionStateUnavailable {
                    reason: io_err("listing sessions directory", &e).to_string(),
                });
                break;
            }
        };
        if !entry.file_type().await.is_ok_and(|t| t.is_file()) {
            continue;
        }
        let Ok(file_name) = entry.file_name().into_string() else {
            continue;
        };
        if let Some(stem) = file_name.strip_suffix(SECTION_SUFFIX) {
            if validate_section_name(stem).is_ok() {
                names.push(stem.to_owned());
            }
        }
    }
    // Directory order is unspecified; sort so restore is deterministic.
    names.sort();

    for name in names {
        match read_section(dir, &name).await {
            Ok(record) => {
                sections.insert(name, record);
            }
            Err(error) => issues.extend(issue_for(name, &error)),
        }
    }
    Ok((sections, issues))
}

/// What the user should be told about a section that could not be loaded.
/// `None` means nothing: the file vanished between listing and reading, so
/// there is nothing to restore and nothing was lost.
fn issue_for(section: String, error: &CoreError) -> Option<RestoreIssue> {
    match error {
        CoreError::Integrity(violation) => Some(RestoreIssue::SectionCorrupt {
            section,
            reason: violation.to_string(),
        }),
        CoreError::Storage(StorageError::NotFound { .. }) => None,
        other => Some(RestoreIssue::SectionUnreadable {
            section,
            reason: other.to_string(),
        }),
    }
}

async fn read_section(dir: &Path, name: &str) -> Result<SectionRecord, CoreError> {
    let file = sealed::read_file(&dir.join(format!("{name}{SECTION_SUFFIX}"))).await?;
    file.verify(name)?;
    let payload: SectionPayload = serde_json::from_value(file.payload)
        .map_err(|e| IntegrityViolation::new(format!("section payload is malformed: {e}")))?;
    Ok(SectionRecord {
        schema_version: file.schema_version,
        saved_at: payload.saved_at,
        session_id: payload.session_id,
        value: payload.value,
    })
}

#[cfg(test)]
mod tests;
