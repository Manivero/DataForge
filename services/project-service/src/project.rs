//! [`ProjectService`] and the [`Project`] handle.
//!
//! # Bundle layout
//!
//! A Project Bundle is a directory (`docs/12_PROJECT_SYSTEM.md` §3.2) that is
//! a *logical view over Core Documents* — this crate does not invent a
//! second storage format:
//!
//! ```text
//! my-project.dfproject/
//! ├── documents/<DocumentId>.*    immutable entity Documents (Core, LocalDocumentStore)
//! ├── snapshots/<SnapshotId>.*    immutable Snapshot records   (Core, LocalDocumentStore)
//! └── history/command.log         append-only Command Log      (Core, FileCommandLog)
//! ```
//!
//! # Model
//!
//! * A **Snapshot** is the Project's complete, consistent state: the set of
//!   Documents it references. Its membership list is the one authoritative
//!   record of which entities exist.
//! * Every Document wraps its payload in an [`EntityEnvelope`] naming the
//!   logical entity ([`EntityKey`]) it holds. One Document is the reserved
//!   [`MANIFEST_KIND`] entity carrying the Project's identity.
//! * [`Project::save`] turns a batch of [`EntityChange`]s into **one** new
//!   Snapshot atomically (all-or-nothing, CORE-INVARIANT-024). Unchanged
//!   entities are carried over by id, so saving one workflow does not
//!   re-write or re-identify the others.
//! * [`ProjectService::open`] verifies every Document the HEAD Snapshot
//!   references. Entity-level problems open the Project **read-only** with
//!   an [`IntegrityReport`] (PRJ-LAW-045); problems that make the Project's
//!   identity unknowable are hard errors.
//!
//! Crash recovery needs no separate step: the Core reconstructs HEAD by
//! replaying only *committed* Command Log entries, so a half-finished save
//! is invisible, and `open` then verifies what it finds (PRJ-LAW-043).
//!
//! # Concurrency
//!
//! One writer per Bundle. Two [`Project`] handles on the same Bundle each
//! track HEAD independently in memory, and no cross-process lock exists yet
//! — see `DECISION_LOG.md` TECH-DEBT-009.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use dataforge_command_log::{CommandLog, FileCommandLog};
use dataforge_common::UtcTimestamp;
use dataforge_data_model::error::{
    BugId, CompatibilityIssue, IntegrityViolation, StorageError, ValidationError,
};
use dataforge_data_model::{CoreError, DocumentId, SnapshotId};
use dataforge_storage::{DocumentStore, LocalDocumentStore, SnapshotContents, StagedDocument};
use uuid::Uuid;

use crate::entity::{EntityChange, EntityEnvelope, EntityKey, EntityRecord};
use crate::integrity::{IntegrityIssue, IntegrityReport};
use crate::manifest::{
    Manifest, PortabilityClass, ProjectId, MANIFEST_ENTITY_ID, MANIFEST_KIND,
    MANIFEST_SCHEMA_VERSION, PROJECT_FORMAT,
};

const HISTORY_DIR: &str = "history";
const LOG_FILE: &str = "command.log";
/// Sub-directories a failed `create` may have made inside a directory the
/// caller supplied, and therefore must remove again.
const CREATED_SUBDIRS: [&str; 3] = ["documents", "snapshots", HISTORY_DIR];

/// Stable identifier for "serializing our own manifest failed" — which
/// cannot happen for these types, but must not panic if it somehow does
/// (CORE-LAW-017). Project-service series `0xd47a_f0c9_01xx`.
const BUG_MANIFEST_ENCODE: u128 = 0xd47a_f0c9_0101;
/// Stable identifier for "the store returned a different number of new
/// Document ids than Documents we staged".
const BUG_COMMIT_ARITY: u128 = 0xd47a_f0c9_0102;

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

fn is_manifest_key(key: &EntityKey) -> bool {
    key.kind() == MANIFEST_KIND
}

/// Creates and opens Projects.
///
/// Stateless today; it exists as the Service-Layer entry point
/// (`docs/02_ARCHITECTURE.md` §8) so shared configuration can be added
/// without changing every call site. It is deliberately a concrete type, not
/// a trait: with a single implementation a trait would be premature
/// abstraction (`17_CODE_STANDARDS.md` CODE-ANTI-019); extract one when a
/// second implementation or a test double is actually needed.
///
/// # Examples
///
/// Create a Project, save an entity, and read it back after reopening:
///
/// ```
/// use dataforge_project_service::{EntityChange, EntityKey, PortabilityClass, ProjectService};
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// let dir = tempfile::tempdir()?;
/// let bundle = dir.path().join("demo.dfproject");
///
/// let mut project = ProjectService::new()
///     .create(&bundle, PortabilityClass::SelfContained)
///     .await?;
/// let workflow = EntityKey::new("workflow", "w1")?;
/// project
///     .save(vec![EntityChange::Put {
///         key: workflow.clone(),
///         schema_version: 1,
///         data: serde_json::json!({ "nodes": 3 }),
///     }])
///     .await?;
/// drop(project);
///
/// // A later run opens the same Bundle; every save was already durable.
/// let reopened = ProjectService::new().open(&bundle).await?;
/// assert!(!reopened.is_read_only());
/// assert_eq!(reopened.read_entity(&workflow).await?.data["nodes"], 3);
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct ProjectService;

impl ProjectService {
    /// Creates the service.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Creates a new Project Bundle at `bundle_dir`.
    ///
    /// The directory may be absent (it and its parents are created) or
    /// present and empty. A failed create removes whatever it made, so a
    /// retry is not blocked by debris.
    ///
    /// # Errors
    /// - [`CoreError::Validation`] if `bundle_dir` exists and is not an empty
    ///   directory — an existing Project or unrelated data is never
    ///   clobbered.
    /// - [`CoreError::Storage`] on I/O failure.
    pub async fn create(
        &self,
        bundle_dir: impl AsRef<Path>,
        portability: PortabilityClass,
    ) -> Result<Project, CoreError> {
        Project::create_inner(bundle_dir.as_ref(), portability, None).await
    }

    /// Opens an existing Project Bundle, verifying its HEAD Snapshot.
    ///
    /// If any entity Document is missing, corrupt or ambiguous the Project
    /// still opens, but **read-only**: inspect [`Project::integrity`] for
    /// why. Reads of healthy entities keep working; [`Project::save`] is
    /// refused (fail closed, PRJ-LAW-045).
    ///
    /// # Errors
    /// - [`CoreError::Storage`] (`NotFound`) if the directory does not exist.
    /// - [`CoreError::Validation`] if it is not a DataForge Project Bundle.
    /// - [`CoreError::Integrity`] if the HEAD Snapshot or the manifest cannot
    ///   be established — the Project's identity is unknowable, so there is
    ///   nothing safe to show.
    /// - [`CoreError::Compatibility`] if the manifest was written by a newer
    ///   build (PRJ-LAW-029).
    pub async fn open(&self, bundle_dir: impl AsRef<Path>) -> Result<Project, CoreError> {
        Project::open_inner(bundle_dir.as_ref(), None).await
    }
}

/// One entry of a Project's [`history`](Project::history).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SnapshotSummary {
    /// The Snapshot.
    pub id: SnapshotId,
    /// The Snapshot it extends; `None` for the first.
    pub parent: Option<SnapshotId>,
    /// When it was created.
    pub created_at: UtcTimestamp,
    /// How many Documents it references (manifest included).
    pub document_count: usize,
}

/// An open Project. Dropping it closes it: every save is durable when
/// [`save`](Self::save) returns, so there is nothing to flush.
pub struct Project {
    store: LocalDocumentStore,
    manifest: Manifest,
    manifest_document: DocumentId,
    head: SnapshotId,
    /// Entity → the Document currently holding it. Excludes the manifest and
    /// any ambiguous (duplicate-claimed) entity. Derived from the HEAD
    /// Snapshot at open; never persisted (single source of truth).
    index: BTreeMap<EntityKey, DocumentId>,
    integrity: IntegrityReport,
}

impl fmt::Debug for Project {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Project")
            .field("id", &self.manifest.project_id)
            .field("head", &self.head)
            .field("entities", &self.index.len())
            .field("read_only", &self.is_read_only())
            .finish_non_exhaustive()
    }
}

impl Project {
    /// The Project's stable identity.
    #[must_use]
    pub fn id(&self) -> ProjectId {
        self.manifest.project_id
    }

    /// The Project's Portability Class.
    #[must_use]
    pub fn portability_class(&self) -> PortabilityClass {
        self.manifest.portability_class
    }

    /// When the Project was created.
    #[must_use]
    pub fn created_at(&self) -> UtcTimestamp {
        self.manifest.created_at
    }

    /// The Snapshot this handle currently considers HEAD.
    #[must_use]
    pub fn head(&self) -> SnapshotId {
        self.head
    }

    /// `true` if the Project opened with integrity issues and refuses saves.
    #[must_use]
    pub fn is_read_only(&self) -> bool {
        !self.integrity.is_clean()
    }

    /// What, if anything, was wrong when the Project was opened.
    #[must_use]
    pub fn integrity(&self) -> &IntegrityReport {
        &self.integrity
    }

    /// The Project's entities (manifest excluded), in key order.
    pub fn entities(&self) -> impl Iterator<Item = &EntityKey> {
        self.index.keys()
    }

    /// Reads one entity, verifying its Document's digest.
    ///
    /// # Errors
    /// - [`CoreError::Storage`] (`NotFound`) if no such entity exists.
    /// - [`CoreError::Integrity`] if its Document is corrupt, or does not
    ///   hold the entity the index says it does.
    pub async fn read_entity(&self, key: &EntityKey) -> Result<EntityRecord, CoreError> {
        let id = self
            .index
            .get(key)
            .copied()
            .ok_or_else(|| StorageError::NotFound {
                resource: format!("entity {key}"),
            })?;
        let doc = self.store.read(id).await?;
        let schema_version = doc.schema_version;
        let (found, data) = EntityEnvelope::unwrap(doc.payload)
            .map_err(|reason| IntegrityViolation::new(format!("document {id}: {reason}")))?;
        if &found != key {
            return Err(IntegrityViolation::new(format!(
                "document {id} holds {found}, expected {key}"
            ))
            .into());
        }
        Ok(EntityRecord {
            key: found,
            schema_version,
            data,
        })
    }

    /// Applies `changes` as **one** new Snapshot, atomically.
    ///
    /// Either every change is durably committed and visible, or none is. On
    /// any error this handle is left exactly as it was, so the call can be
    /// retried. Returns `Ok(None)` for an empty batch (nothing to commit).
    ///
    /// # Errors
    /// - [`CoreError::Validation`] if the Project is read-only, the batch
    ///   touches the same entity twice, touches the reserved manifest, or
    ///   removes an entity that does not exist. Checked before anything is
    ///   written.
    /// - [`CoreError::Conflict`] if HEAD moved underneath this handle.
    /// - [`CoreError::Storage`] on I/O failure.
    pub async fn save(
        &mut self,
        changes: Vec<EntityChange>,
    ) -> Result<Option<SnapshotId>, CoreError> {
        if let Some(issue) = self.integrity.issues.first() {
            return Err(ValidationError::new(format!(
                "project is read-only because it failed integrity checks (first issue: {issue})"
            ))
            .into());
        }
        if changes.is_empty() {
            return Ok(None);
        }

        let mut touched: BTreeSet<EntityKey> = BTreeSet::new();
        let mut put_keys: Vec<EntityKey> = Vec::new();
        let mut drafts: Vec<StagedDocument> = Vec::new();
        let mut removed: Vec<EntityKey> = Vec::new();

        for change in changes {
            let key = match &change {
                EntityChange::Put { key, .. } | EntityChange::Remove(key) => key.clone(),
            };
            if is_manifest_key(&key) {
                return Err(ValidationError::new(
                    "the project manifest is managed by the Project System and cannot be changed",
                )
                .into());
            }
            if !touched.insert(key.clone()) {
                return Err(ValidationError::new(format!(
                    "entity {key} appears more than once in one save; the batch is ambiguous"
                ))
                .into());
            }
            match change {
                EntityChange::Put {
                    key,
                    schema_version,
                    data,
                } => {
                    drafts.push(StagedDocument {
                        schema_version,
                        payload: EntityEnvelope::wrap(&key, data),
                    });
                    put_keys.push(key);
                }
                EntityChange::Remove(key) => {
                    if !self.index.contains_key(&key) {
                        return Err(ValidationError::new(format!(
                            "cannot remove entity {key}: it does not exist"
                        ))
                        .into());
                    }
                    removed.push(key);
                }
            }
        }

        // Manifest first, then every untouched entity in key order: a
        // deterministic Snapshot membership list.
        let mut contents = SnapshotContents::new().with_carried_over(self.manifest_document);
        for (key, id) in &self.index {
            if !touched.contains(key) {
                contents = contents.with_carried_over(*id);
            }
        }
        for draft in drafts {
            contents = contents.with_new_document(draft);
        }

        let commit = self
            .store
            .commit_snapshot(contents, Some(self.head))
            .await?;

        // Only now — after the commit is durable — is in-memory state
        // updated, so a failed save leaves this handle untouched.
        if commit.new_document_ids.len() != put_keys.len() {
            return Err(internal_bug(BUG_COMMIT_ARITY));
        }
        for (key, id) in put_keys.into_iter().zip(commit.new_document_ids) {
            self.index.insert(key, id);
        }
        for key in &removed {
            self.index.remove(key);
        }
        self.head = commit.receipt.snapshot_id;
        Ok(Some(self.head))
    }

    /// The Snapshot chain from HEAD back to the first, newest first.
    ///
    /// # Errors
    /// [`CoreError::Integrity`] if a Snapshot record is corrupt or the
    /// parent chain loops; [`CoreError::Storage`] on I/O failure.
    pub async fn history(&self) -> Result<Vec<SnapshotSummary>, CoreError> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut next = Some(self.head);
        while let Some(id) = next {
            if !seen.insert(id) {
                return Err(
                    IntegrityViolation::new("snapshot parent chain contains a cycle").into(),
                );
            }
            let record = self.store.read_snapshot(id).await?;
            out.push(SnapshotSummary {
                id: record.id,
                parent: record.parent,
                created_at: record.created_at,
                document_count: record.document_ids.len(),
            });
            next = record.parent;
        }
        Ok(out)
    }

    /// The Document currently holding `key`. Test-only: callers never need
    /// Document ids, only entities.
    #[cfg(test)]
    pub(crate) fn document_id_of(&self, key: &EntityKey) -> Option<DocumentId> {
        self.index.get(key).copied()
    }

    pub(crate) async fn create_inner(
        dir: &Path,
        portability: PortabilityClass,
        log: Option<Arc<dyn CommandLog>>,
    ) -> Result<Self, CoreError> {
        let created_dir = prepare_empty_dir(dir).await?;
        match Self::create_in_empty_dir(dir, portability, log).await {
            Ok(project) => Ok(project),
            Err(e) => {
                cleanup_failed_create(dir, created_dir).await;
                Err(e)
            }
        }
    }

    async fn create_in_empty_dir(
        dir: &Path,
        portability: PortabilityClass,
        log: Option<Arc<dyn CommandLog>>,
    ) -> Result<Self, CoreError> {
        let history = dir.join(HISTORY_DIR);
        tokio::fs::create_dir_all(&history)
            .await
            .map_err(|e| io_err("creating history directory", &e))?;
        let log: Arc<dyn CommandLog> = match log {
            Some(log) => log,
            None => Arc::new(FileCommandLog::open(history.join(LOG_FILE)).await?),
        };
        let store = LocalDocumentStore::open(dir, log).await?;

        let manifest = Manifest {
            format: PROJECT_FORMAT.to_owned(),
            project_id: ProjectId::new(),
            portability_class: portability,
            created_at: UtcTimestamp::now(),
        };
        let data =
            serde_json::to_value(&manifest).map_err(|_| internal_bug(BUG_MANIFEST_ENCODE))?;
        let draft = StagedDocument {
            schema_version: MANIFEST_SCHEMA_VERSION,
            payload: EntityEnvelope::wrap(&EntityKey::manifest(), data),
        };
        let commit = store
            .commit_snapshot(SnapshotContents::new().with_new_document(draft), None)
            .await?;
        let manifest_document = commit
            .new_document_ids
            .first()
            .copied()
            .ok_or_else(|| internal_bug(BUG_COMMIT_ARITY))?;

        Ok(Self {
            store,
            manifest,
            manifest_document,
            head: commit.receipt.snapshot_id,
            index: BTreeMap::new(),
            integrity: IntegrityReport::default(),
        })
    }

    pub(crate) async fn open_inner(
        dir: &Path,
        log: Option<Arc<dyn CommandLog>>,
    ) -> Result<Self, CoreError> {
        match tokio::fs::metadata(dir).await {
            Ok(m) if m.is_dir() => {}
            Ok(_) => return Err(not_a_bundle()),
            Err(e) => return Err(io_err("project bundle", &e)),
        }
        // `FileCommandLog::open` creates a missing log, so opening an
        // arbitrary directory would silently *turn it into* a Bundle.
        // Require the log to already exist as the "this is a Bundle" marker.
        let log_path = dir.join(HISTORY_DIR).join(LOG_FILE);
        match tokio::fs::metadata(&log_path).await {
            Ok(m) if m.is_file() => {}
            Ok(_) => return Err(not_a_bundle()),
            Err(e) if e.kind() == ErrorKind::NotFound => return Err(not_a_bundle()),
            Err(e) => return Err(io_err("inspecting project bundle", &e)),
        }
        let log: Arc<dyn CommandLog> = match log {
            Some(log) => log,
            None => Arc::new(FileCommandLog::open(&log_path).await?),
        };
        let store = LocalDocumentStore::open(dir, log).await?;

        let head = store
            .current_snapshot()
            .await
            .ok_or_else(|| IntegrityViolation::new("project has no committed snapshot"))?;
        let snapshot = store.read_snapshot(head).await?;
        let scan = scan_snapshot(&store, &snapshot.document_ids).await?;

        let ResolvedManifest {
            document_id: manifest_document,
            manifest,
        } = resolve_manifest(scan.manifests, scan.issues.len())?;

        let mut issues = scan.issues;
        let mut index = BTreeMap::new();
        for (key, ids) in scan.claims {
            if let [only] = ids.as_slice() {
                index.insert(key, *only);
            } else {
                issues.push(IntegrityIssue::DuplicateEntity {
                    key,
                    document_ids: ids,
                });
            }
        }

        Ok(Self {
            store,
            manifest,
            manifest_document,
            head,
            index,
            integrity: IntegrityReport { issues },
        })
    }
}

fn not_a_bundle() -> CoreError {
    ValidationError::new("the path is not a DataForge project bundle").into()
}

/// Returns `true` if the directory had to be created (so a failure can
/// remove it entirely).
async fn prepare_empty_dir(dir: &Path) -> Result<bool, CoreError> {
    match tokio::fs::metadata(dir).await {
        Ok(m) if !m.is_dir() => Err(ValidationError::new(
            "cannot create a project here: the path exists and is not a directory",
        )
        .into()),
        Ok(_) => {
            let mut entries = tokio::fs::read_dir(dir)
                .await
                .map_err(|e| io_err("reading bundle directory", &e))?;
            let first = entries
                .next_entry()
                .await
                .map_err(|e| io_err("reading bundle directory", &e))?;
            if first.is_some() {
                return Err(ValidationError::new(
                    "cannot create a project here: the directory is not empty",
                )
                .into());
            }
            Ok(false)
        }
        Err(e) if e.kind() == ErrorKind::NotFound => {
            tokio::fs::create_dir_all(dir)
                .await
                .map_err(|e| io_err("creating bundle directory", &e))?;
            Ok(true)
        }
        Err(e) => Err(io_err("inspecting bundle directory", &e)),
    }
}

/// Best-effort: a failure here must not mask the error that caused it.
async fn cleanup_failed_create(dir: &Path, created_dir: bool) {
    if created_dir {
        let _ = tokio::fs::remove_dir_all(dir).await;
    } else {
        for sub in CREATED_SUBDIRS {
            let _ = tokio::fs::remove_dir_all(dir.join(sub)).await;
        }
    }
}

struct Scan {
    /// `(document, schema_version, manifest data)` for each manifest found.
    manifests: Vec<(DocumentId, u32, serde_json::Value)>,
    /// Entity → every Document claiming it.
    claims: BTreeMap<EntityKey, Vec<DocumentId>>,
    issues: Vec<IntegrityIssue>,
}

/// Reads every Document the Snapshot references, sorting them into
/// manifest / entity claims / issues. A *transient* failure (I/O,
/// permissions) aborts the open rather than being misreported as corruption.
async fn scan_snapshot(store: &LocalDocumentStore, ids: &[DocumentId]) -> Result<Scan, CoreError> {
    let mut scan = Scan {
        manifests: Vec::new(),
        claims: BTreeMap::new(),
        issues: Vec::new(),
    };
    for &document_id in ids {
        let doc = match store.read(document_id).await {
            Ok(doc) => doc,
            Err(CoreError::Storage(StorageError::NotFound { .. })) => {
                scan.issues
                    .push(IntegrityIssue::DocumentMissing { document_id });
                continue;
            }
            Err(CoreError::Integrity(violation)) => {
                scan.issues.push(IntegrityIssue::DocumentCorrupt {
                    document_id,
                    reason: violation.to_string(),
                });
                continue;
            }
            Err(CoreError::Storage(StorageError::Corrupt { reason })) => {
                scan.issues.push(IntegrityIssue::DocumentCorrupt {
                    document_id,
                    reason,
                });
                continue;
            }
            Err(other) => return Err(other),
        };
        let schema_version = doc.schema_version;
        match EntityEnvelope::unwrap(doc.payload) {
            Err(reason) => scan.issues.push(IntegrityIssue::DocumentMalformed {
                document_id,
                reason,
            }),
            Ok((key, data)) if is_manifest_key(&key) => {
                if key.id() == MANIFEST_ENTITY_ID {
                    scan.manifests.push((document_id, schema_version, data));
                } else {
                    scan.issues.push(IntegrityIssue::DocumentMalformed {
                        document_id,
                        reason: "reserved manifest kind with an unexpected entity id".to_owned(),
                    });
                }
            }
            Ok((key, _)) => scan.claims.entry(key).or_default().push(document_id),
        }
    }
    Ok(scan)
}

struct ResolvedManifest {
    document_id: DocumentId,
    manifest: Manifest,
}

/// Establishes the Project's identity from the manifests found. Any failure
/// here is a hard error: without a trustworthy manifest there is no Project
/// to show, not even read-only.
fn resolve_manifest(
    mut manifests: Vec<(DocumentId, u32, serde_json::Value)>,
    other_issue_count: usize,
) -> Result<ResolvedManifest, CoreError> {
    if manifests.len() > 1 {
        return Err(
            IntegrityViolation::new("snapshot contains more than one project manifest").into(),
        );
    }
    let Some((document_id, schema_version, data)) = manifests.pop() else {
        return Err(IntegrityViolation::new(format!(
            "snapshot contains no project manifest ({other_issue_count} other document(s) were unreadable or invalid)"
        ))
        .into());
    };
    if schema_version > MANIFEST_SCHEMA_VERSION {
        return Err(CompatibilityIssue::new(format!(
            "project manifest schema v{schema_version} is newer than the supported v{MANIFEST_SCHEMA_VERSION}; upgrade DataForge to open this project"
        ))
        .into());
    }
    let manifest: Manifest = serde_json::from_value(data)
        .map_err(|e| IntegrityViolation::new(format!("project manifest is malformed: {e}")))?;
    if manifest.format != PROJECT_FORMAT {
        return Err(ValidationError::new("unrecognized project format").into());
    }
    Ok(ResolvedManifest {
        document_id,
        manifest,
    })
}

#[cfg(test)]
mod tests;
