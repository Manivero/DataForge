//! Document storage and the write-ahead commit protocol.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use dataforge_command_log::CommandLog;
use dataforge_common::{ContentDigest, UtcTimestamp};
use dataforge_data_model::error::{IntegrityViolation, StorageError, ValidationError};
use dataforge_data_model::{CommandId, CoreError, DocumentId, SnapshotId};
use tokio::sync::Mutex;

use crate::io_util::io_err;
use crate::sealed::{self, SealedFile};
use crate::snapshot::SnapshotRecord;

/// A Document draft, not yet committed.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct StagedDocument {
    /// The schema version this payload conforms to.
    pub schema_version: u32,
    /// The Document's content. Deliberately opaque (`serde_json::Value`) —
    /// this crate has no notion of what a Workflow or a Project *is*.
    pub payload: serde_json::Value,
}

/// A Document that has been read back and had its digest verified (or,
/// via [`DocumentStore::open_read_only`], explicitly *not* verified).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VerifiedDocument {
    /// This Document's identity.
    pub id: DocumentId,
    /// The schema version it was committed with.
    pub schema_version: u32,
    /// The digest computed over its canonical payload bytes at commit time.
    pub content_digest: ContentDigest,
    /// The Document's content.
    pub payload: serde_json::Value,
    /// `true` if returned by [`DocumentStore::open_read_only`] after a
    /// failed integrity check — MUST be treated as display-only.
    pub is_read_only: bool,
}

/// The durable outcome of a successful [`DocumentStore::commit`]. Matches
/// the normative shape in `docs/05_CORE_ENGINE.md` §3 exactly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CommitReceipt {
    /// The Command Log entry this commit was recorded under.
    pub command_id: CommandId,
    /// The new Snapshot this commit produced.
    pub snapshot_id: SnapshotId,
    /// When the commit was durably recorded.
    pub committed_at: UtcTimestamp,
}

/// What a new Snapshot should contain: Documents staged for this commit,
/// plus Documents already committed to this store that the new Snapshot
/// keeps referencing unchanged.
///
/// This is how a multi-Document entity (a Project: manifest, workflows,
/// annotations, ...) is committed atomically (`docs/05_CORE_ENGINE.md`
/// CORE-INVARIANT-024) *and* how an edit to one of its Documents avoids
/// re-committing — and re-identifying — all the others: unchanged Documents
/// are carried over by id and structurally shared between Snapshots, the
/// way unchanged files are shared between Git trees.
#[derive(Debug, Clone, Default)]
#[non_exhaustive]
pub struct SnapshotContents {
    /// Newly staged Documents; each is minted a fresh [`DocumentId`] at commit.
    pub new_documents: Vec<StagedDocument>,
    /// Existing Documents to keep referencing, unchanged.
    pub carried_over: Vec<DocumentId>,
}

impl SnapshotContents {
    /// Empty contents (not committable until something is added).
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a newly staged Document (builder-style).
    #[must_use]
    pub fn with_new_document(mut self, draft: StagedDocument) -> Self {
        self.new_documents.push(draft);
        self
    }

    /// Carries an already-committed Document into the new Snapshot
    /// unchanged (builder-style).
    #[must_use]
    pub fn with_carried_over(mut self, id: DocumentId) -> Self {
        self.carried_over.push(id);
        self
    }
}

/// The outcome of [`DocumentStore::commit_snapshot`]: the normative
/// [`CommitReceipt`], plus the identities minted for the newly staged
/// Documents (which the caller needs in order to read them back).
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct SnapshotCommit {
    /// The durable commit receipt.
    pub receipt: CommitReceipt,
    /// Ids minted for [`SnapshotContents::new_documents`], in the same order.
    pub new_document_ids: Vec<DocumentId>,
}

/// Content-addressed, schema-versioned, write-ahead-committed Document
/// storage.
///
/// **Scope note (this milestone):** one instance owns exactly one linear
/// Snapshot lineage. Per-Project lineage isolation is expected via one
/// instance per Project (Project System, Milestone 6).
#[async_trait]
pub trait DocumentStore: Send + Sync {
    /// Reads a Document, verifying its digest.
    ///
    /// # Errors
    /// Returns [`CoreError::Storage`] (`StorageError::NotFound`) if `id`
    /// does not exist, or [`CoreError::Integrity`] on a digest mismatch.
    async fn read(&self, id: DocumentId) -> Result<VerifiedDocument, CoreError>;

    /// Commits a Document draft, producing a new Snapshot.
    /// `expected_parent` MUST match current HEAD or this returns
    /// [`CoreError::Conflict`].
    ///
    /// # Errors
    /// Returns [`CoreError::Conflict`] on a precondition mismatch, or
    /// [`CoreError::Storage`] on I/O failure. Never leaves a partially
    /// written Document.
    async fn commit(
        &self,
        draft: StagedDocument,
        expected_parent: Option<SnapshotId>,
    ) -> Result<CommitReceipt, CoreError>;

    /// Atomically commits **one** new Snapshot that references every
    /// Document in `contents`: the newly staged ones (each minted a fresh
    /// [`DocumentId`]) and the carried-over ones (already committed here).
    ///
    /// All-or-nothing from the Snapshot's point of view
    /// (`docs/05_CORE_ENGINE.md` CORE-INVARIANT-024): every new Document is
    /// durably written *before* the Snapshot that references it, and the
    /// Snapshot only becomes visible once the Command Log's `committed`
    /// marker lands. A failure at any earlier point leaves, at worst,
    /// unreferenced orphan files, never a visible Snapshot with a missing
    /// Document.
    ///
    /// The Snapshot's `document_ids` lists the carried-over Documents first
    /// (in the order given), then the new ones (in the order given).
    ///
    /// # Errors
    /// - [`CoreError::Validation`] if `contents` is empty, carries the same
    ///   Document over twice, or carries over a Document that does not exist
    ///   in this store. Checked before anything is written, so a rejected
    ///   commit leaves no files behind.
    /// - [`CoreError::Conflict`] if `expected_parent` is not the current HEAD.
    /// - Typed I/O failures as [`CoreError::Storage`].
    async fn commit_snapshot(
        &self,
        contents: SnapshotContents,
        expected_parent: Option<SnapshotId>,
    ) -> Result<SnapshotCommit, CoreError>;

    /// Reads the [`SnapshotRecord`] for `id` — the set of Documents it
    /// references and its parent link — so a caller can open a Snapshot and
    /// enumerate its contents.
    ///
    /// # Errors
    /// - [`CoreError::Storage`] (`NotFound`) if no such Snapshot exists.
    /// - [`CoreError::Integrity`] if the record is unparseable or its
    ///   recorded id does not match the id it was stored under.
    async fn read_snapshot(&self, id: SnapshotId) -> Result<SnapshotRecord, CoreError>;

    /// Opens a Document already known to have failed an integrity check,
    /// bypassing verification, so it can still be inspected. Never
    /// auto-repairs.
    ///
    /// # Errors
    /// Returns [`CoreError::Storage`] (`StorageError::NotFound`) if `id`
    /// does not exist at all, or [`CoreError::Integrity`] if the stored
    /// bytes are not even parseable.
    async fn open_read_only(
        &self,
        id: DocumentId,
        reason: IntegrityViolation,
    ) -> Result<VerifiedDocument, CoreError>;

    /// The Snapshot this store's next `commit` will treat as its parent.
    /// `None` if nothing has been committed yet.
    async fn current_snapshot(&self) -> Option<SnapshotId>;
}

/// A [`DocumentStore`] backed by the local filesystem, with every commit's
/// durability step 4 (`docs/05_CORE_ENGINE.md` §4) recorded through an
/// injected [`CommandLog`].
pub struct LocalDocumentStore {
    root: PathBuf,
    command_log: Arc<dyn CommandLog>,
    /// Guards the entire commit sequence so two concurrent `commit` calls
    /// cannot both observe the same HEAD as their parent.
    head: Mutex<Option<SnapshotId>>,
}

impl LocalDocumentStore {
    /// Opens (creating if necessary) a document store rooted at `root`,
    /// reconstructing HEAD by replaying `command_log`'s committed entries
    /// — HEAD is derived from the log, never trusted from a separate file
    /// that could drift out of sync with it (see `DECISION_LOG.md`
    /// DECISION-008).
    ///
    /// # Errors
    /// Returns [`CoreError::Storage`] if required subdirectories cannot be
    /// created, or any error `command_log.read_committed()` returns.
    pub async fn open(
        root: impl AsRef<Path>,
        command_log: Arc<dyn CommandLog>,
    ) -> Result<Self, CoreError> {
        let root = root.as_ref().to_path_buf();
        tokio::fs::create_dir_all(root.join("documents"))
            .await
            .map_err(|e| io_err("creating documents directory", &e))?;
        tokio::fs::create_dir_all(root.join("snapshots"))
            .await
            .map_err(|e| io_err("creating snapshots directory", &e))?;
        let head = Self::reconstruct_head(&command_log).await?;
        Ok(Self {
            root,
            command_log,
            head: Mutex::new(head),
        })
    }

    async fn reconstruct_head(
        command_log: &Arc<dyn CommandLog>,
    ) -> Result<Option<SnapshotId>, CoreError> {
        let committed = command_log.read_committed().await?;
        let last_document_commit = committed.iter().rev().find(|e| {
            e.intent
                .get("kind")
                .and_then(|k| k.as_str())
                .is_some_and(|kind| kind == "snapshot_committed" || kind == "document_committed")
        });
        let Some(entry) = last_document_commit else {
            return Ok(None);
        };
        let snapshot_id_str = entry
            .intent
            .get("snapshot_id")
            .and_then(|v| v.as_str())
            .ok_or_else(|| {
                IntegrityViolation::new("command log entry missing snapshot_id")
                    .with_entity("command-log")
            })?;
        let uuid = uuid::Uuid::parse_str(snapshot_id_str).map_err(|e| {
            IntegrityViolation::new(format!("command log snapshot_id is not a UUID: {e}"))
        })?;
        Ok(Some(SnapshotId::from_instance_id(
            dataforge_common::InstanceId::from_uuid(uuid),
        )))
    }

    fn document_path(&self, id: DocumentId) -> PathBuf {
        self.root.join("documents").join(format!("{id}.document"))
    }

    fn snapshot_path(&self, id: SnapshotId) -> PathBuf {
        self.root.join("snapshots").join(format!("{id}.snapshot"))
    }
}

#[async_trait]
impl DocumentStore for LocalDocumentStore {
    async fn read(&self, id: DocumentId) -> Result<VerifiedDocument, CoreError> {
        let envelope = sealed::read_file(&self.document_path(id)).await?;
        envelope.verify(&id.to_string())?;
        Ok(VerifiedDocument {
            id,
            schema_version: envelope.schema_version,
            content_digest: envelope.content_digest,
            payload: envelope.payload,
            is_read_only: false,
        })
    }

    async fn commit(
        &self,
        draft: StagedDocument,
        expected_parent: Option<SnapshotId>,
    ) -> Result<CommitReceipt, CoreError> {
        // One durable commit path (CORE-INVARIANT-011): a single-Document
        // commit is a Snapshot with exactly one new Document.
        let committed = self
            .commit_snapshot(
                SnapshotContents::new().with_new_document(draft),
                expected_parent,
            )
            .await?;
        Ok(committed.receipt)
    }

    async fn commit_snapshot(
        &self,
        contents: SnapshotContents,
        expected_parent: Option<SnapshotId>,
    ) -> Result<SnapshotCommit, CoreError> {
        // Step 1 (docs/05_CORE_ENGINE.md §4): validate preconditions. Pure
        // and side-effect-free, so a rejection leaves nothing on disk.
        if contents.new_documents.is_empty() && contents.carried_over.is_empty() {
            return Err(CoreError::Validation(
                ValidationError::new("a Snapshot must reference at least one Document")
                    .with_field("contents"),
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        for id in &contents.carried_over {
            if !seen.insert(*id) {
                return Err(CoreError::Validation(
                    ValidationError::new(format!("Document {id} is carried over more than once"))
                        .with_field("carried_over"),
                ));
            }
        }

        let mut head = self.head.lock().await;
        if *head != expected_parent {
            return Err(dataforge_data_model::error::Conflict::new(
                expected_parent.map(|s| s.to_string()),
                head.map(|s| s.to_string()),
            )
            .into());
        }

        // Carried-over Documents must already exist, so the Snapshot never
        // references a missing Document (CORE-INVARIANT-001). Existence is
        // checked here; full digest verification happens on `read`.
        for id in &contents.carried_over {
            let exists = tokio::fs::try_exists(self.document_path(*id))
                .await
                .map_err(|e| io_err("checking a carried-over Document", &e))?;
            if !exists {
                return Err(CoreError::Validation(
                    ValidationError::new(format!(
                        "carried-over Document {id} does not exist in this store"
                    ))
                    .with_field("carried_over"),
                ));
            }
        }

        // Steps 2-3: write every new Document (temp + fsync + atomic rename)
        // *before* the Snapshot that references them. A crash from here until
        // the commit marker below leaves only unreferenced orphan files.
        let mut new_document_ids = Vec::with_capacity(contents.new_documents.len());
        for draft in contents.new_documents {
            let document_id = DocumentId::new();
            let envelope = SealedFile::seal(draft.schema_version, draft.payload)?;
            sealed::write_atomically(&self.document_path(document_id), &envelope.to_bytes()?)
                .await?;
            new_document_ids.push(document_id);
        }

        let snapshot_id = SnapshotId::new();
        let mut document_ids = contents.carried_over.clone();
        document_ids.extend_from_slice(&new_document_ids);
        let snapshot = SnapshotRecord {
            id: snapshot_id,
            parent: *head,
            document_ids,
            created_at: UtcTimestamp::now(),
        };
        let snapshot_bytes =
            serde_json::to_vec(&snapshot).map_err(|e| io_err("serializing snapshot record", &e))?;
        sealed::write_atomically(&self.snapshot_path(snapshot_id), &snapshot_bytes).await?;

        // Steps 4-5: append and flush the `committed` record; only then is
        // the Snapshot visible (HEAD is reconstructed from committed log
        // entries) and success returned to the caller.
        let intent = serde_json::json!({
            "kind": "snapshot_committed",
            "snapshot_id": snapshot_id.to_string(),
            "document_ids": new_document_ids.iter().map(ToString::to_string).collect::<Vec<_>>(),
            "carried_over": contents.carried_over.iter().map(ToString::to_string).collect::<Vec<_>>(),
        });
        let (command_id, _sequence_number) = self
            .command_log
            .append_prepared(intent, expected_parent)
            .await?;
        self.command_log.mark_committed(command_id).await?;
        *head = Some(snapshot_id);

        Ok(SnapshotCommit {
            receipt: CommitReceipt {
                command_id,
                snapshot_id,
                committed_at: UtcTimestamp::now(),
            },
            new_document_ids,
        })
    }

    async fn read_snapshot(&self, id: SnapshotId) -> Result<SnapshotRecord, CoreError> {
        let bytes = match tokio::fs::read(self.snapshot_path(id)).await {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(StorageError::NotFound {
                    resource: format!("{id}.snapshot"),
                }
                .into());
            }
            Err(e) => return Err(io_err("reading a Snapshot record", &e)),
        };
        let record: SnapshotRecord = serde_json::from_slice(&bytes).map_err(|e| {
            CoreError::from(IntegrityViolation::new(format!(
                "snapshot record is not valid JSON: {e}"
            )))
        })?;
        if record.id != id {
            return Err(IntegrityViolation::new(
                "snapshot record id does not match the id it was stored under",
            )
            .into());
        }
        Ok(record)
    }

    async fn open_read_only(
        &self,
        id: DocumentId,
        reason: IntegrityViolation,
    ) -> Result<VerifiedDocument, CoreError> {
        let _ = reason; // accepted for the caller's own diagnostics
        let envelope = sealed::read_file(&self.document_path(id)).await?;
        Ok(VerifiedDocument {
            id,
            schema_version: envelope.schema_version,
            content_digest: envelope.content_digest,
            payload: envelope.payload,
            is_read_only: true,
        })
    }

    async fn current_snapshot(&self) -> Option<SnapshotId> {
        *self.head.lock().await
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use dataforge_command_log::FileCommandLog;

    async fn open_temp() -> (tempfile::TempDir, LocalDocumentStore) {
        let dir = tempfile::tempdir().unwrap();
        let log = Arc::new(
            FileCommandLog::open(dir.path().join("command.log"))
                .await
                .unwrap(),
        );
        let store = LocalDocumentStore::open(dir.path().join("storage"), log)
            .await
            .unwrap();
        (dir, store)
    }

    fn draft(payload: serde_json::Value) -> StagedDocument {
        StagedDocument {
            schema_version: 1,
            payload,
        }
    }

    async fn store_only_document_id(
        store: &LocalDocumentStore,
        snapshot_id: SnapshotId,
    ) -> DocumentId {
        let bytes = tokio::fs::read(store.snapshot_path(snapshot_id))
            .await
            .unwrap();
        let snap: SnapshotRecord = serde_json::from_slice(&bytes).unwrap();
        snap.document_ids[0]
    }

    #[tokio::test]
    async fn fresh_store_has_no_head() {
        let (_dir, store) = open_temp().await;
        assert_eq!(store.current_snapshot().await, None);
    }

    #[tokio::test]
    async fn commit_then_read_round_trips_and_advances_head() {
        let (_dir, store) = open_temp().await;
        let receipt = store
            .commit(draft(serde_json::json!({"name": "first"})), None)
            .await
            .unwrap();
        assert_eq!(store.current_snapshot().await, Some(receipt.snapshot_id));
        let doc_id = store_only_document_id(&store, receipt.snapshot_id).await;
        let doc = store.read(doc_id).await.unwrap();
        assert_eq!(doc.payload, serde_json::json!({"name": "first"}));
        assert!(!doc.is_read_only);
    }

    #[tokio::test]
    async fn commit_with_wrong_expected_parent_is_rejected_as_conflict() {
        let (_dir, store) = open_temp().await;
        store
            .commit(draft(serde_json::json!({"n": 1})), None)
            .await
            .unwrap();
        let result = store.commit(draft(serde_json::json!({"n": 2})), None).await;
        assert!(matches!(result, Err(CoreError::Conflict(_))));
    }

    #[tokio::test]
    async fn commit_chain_with_correct_expected_parent_succeeds() {
        let (_dir, store) = open_temp().await;
        let r1 = store
            .commit(draft(serde_json::json!({"n": 1})), None)
            .await
            .unwrap();
        let r2 = store
            .commit(draft(serde_json::json!({"n": 2})), Some(r1.snapshot_id))
            .await
            .unwrap();
        assert_eq!(store.current_snapshot().await, Some(r2.snapshot_id));
    }

    #[tokio::test]
    async fn head_survives_a_reopen_by_replaying_the_command_log() {
        let dir = tempfile::tempdir().unwrap();
        let log_path = dir.path().join("command.log");
        let storage_path = dir.path().join("storage");
        let receipt = {
            let log = Arc::new(FileCommandLog::open(&log_path).await.unwrap());
            let store = LocalDocumentStore::open(&storage_path, log).await.unwrap();
            store
                .commit(draft(serde_json::json!({"n": 1})), None)
                .await
                .unwrap()
        };
        let log = Arc::new(FileCommandLog::open(&log_path).await.unwrap());
        let store = LocalDocumentStore::open(&storage_path, log).await.unwrap();
        assert_eq!(store.current_snapshot().await, Some(receipt.snapshot_id));
    }

    #[tokio::test]
    async fn reading_a_tampered_document_fails_closed_but_open_read_only_still_shows_it() {
        let (_dir, store) = open_temp().await;
        let receipt = store
            .commit(draft(serde_json::json!({"n": 1})), None)
            .await
            .unwrap();
        let doc_id = store_only_document_id(&store, receipt.snapshot_id).await;
        let path = store.document_path(doc_id);
        let mut envelope: SealedFile =
            serde_json::from_slice(&tokio::fs::read(&path).await.unwrap()).unwrap();
        envelope.payload = serde_json::json!({"n": 999});
        tokio::fs::write(&path, serde_json::to_vec(&envelope).unwrap())
            .await
            .unwrap();

        let strict_result = store.read(doc_id).await;
        assert!(matches!(strict_result, Err(CoreError::Integrity(_))));

        let degraded = store
            .open_read_only(doc_id, IntegrityViolation::new("test-induced tamper"))
            .await
            .unwrap();
        assert!(degraded.is_read_only);
        assert_eq!(degraded.payload, serde_json::json!({"n": 999}));
    }

    #[tokio::test]
    async fn json_object_keys_serialize_in_sorted_not_insertion_order() {
        let value = serde_json::json!({"zebra": 1, "apple": 2, "mango": 3});
        let bytes = serde_json::to_vec(&value).unwrap();
        let s = String::from_utf8(bytes).unwrap();
        assert_eq!(s, r#"{"apple":2,"mango":3,"zebra":1}"#);
    }

    #[tokio::test]
    async fn reading_an_unknown_document_id_fails_closed_not_found() {
        let (_dir, store) = open_temp().await;
        let result = store.read(DocumentId::new()).await;
        assert!(matches!(
            result,
            Err(CoreError::Storage(StorageError::NotFound { .. }))
        ));
    }

    // ---------------------------------------------------------------
    // Multi-Document atomic commits (resolves TECH-DEBT-007)
    // ---------------------------------------------------------------

    fn documents_dir(store: &LocalDocumentStore) -> std::path::PathBuf {
        store
            .document_path(DocumentId::new())
            .parent()
            .unwrap()
            .to_path_buf()
    }

    fn count_files(dir: &std::path::Path) -> usize {
        std::fs::read_dir(dir).unwrap().count()
    }

    #[tokio::test]
    async fn commit_snapshot_with_several_new_documents_is_readable_and_ordered() {
        let (_dir, store) = open_temp().await;
        let contents = SnapshotContents::new()
            .with_new_document(draft(serde_json::json!({"n": 1})))
            .with_new_document(draft(serde_json::json!({"n": 2})))
            .with_new_document(draft(serde_json::json!({"n": 3})));

        let committed = store.commit_snapshot(contents, None).await.unwrap();

        assert_eq!(committed.new_document_ids.len(), 3);
        for (i, id) in committed.new_document_ids.iter().enumerate() {
            let doc = store.read(*id).await.unwrap();
            assert_eq!(doc.payload, serde_json::json!({"n": i + 1}));
        }
        let record = store
            .read_snapshot(committed.receipt.snapshot_id)
            .await
            .unwrap();
        assert_eq!(record.document_ids, committed.new_document_ids);
        assert_eq!(record.parent, None);
        assert_eq!(
            store.current_snapshot().await,
            Some(committed.receipt.snapshot_id)
        );
    }

    #[tokio::test]
    async fn carried_over_documents_are_shared_between_snapshots_and_listed_first() {
        let (_dir, store) = open_temp().await;
        let first = store
            .commit_snapshot(
                SnapshotContents::new()
                    .with_new_document(draft(serde_json::json!({"name": "manifest"})))
                    .with_new_document(draft(serde_json::json!({"name": "workflow-v1"}))),
                None,
            )
            .await
            .unwrap();
        let (manifest_id, workflow_v1_id) = (first.new_document_ids[0], first.new_document_ids[1]);

        // "Edit" the workflow: keep the manifest as-is, replace the workflow.
        let second = store
            .commit_snapshot(
                SnapshotContents::new()
                    .with_new_document(draft(serde_json::json!({"name": "workflow-v2"})))
                    .with_carried_over(manifest_id),
                Some(first.receipt.snapshot_id),
            )
            .await
            .unwrap();
        let workflow_v2_id = second.new_document_ids[0];

        let record = store
            .read_snapshot(second.receipt.snapshot_id)
            .await
            .unwrap();
        assert_eq!(
            record.document_ids,
            vec![manifest_id, workflow_v2_id],
            "carried-over first, then new"
        );
        assert_eq!(record.parent, Some(first.receipt.snapshot_id));

        // The carried-over Document kept its identity and content; the
        // replaced one is still readable too (Documents are immutable).
        assert_eq!(
            store.read(manifest_id).await.unwrap().payload,
            serde_json::json!({"name": "manifest"})
        );
        assert_eq!(
            store.read(workflow_v1_id).await.unwrap().payload,
            serde_json::json!({"name": "workflow-v1"})
        );
    }

    #[tokio::test]
    async fn empty_contents_are_rejected_without_side_effects() {
        let (_dir, store) = open_temp().await;
        let before = count_files(&documents_dir(&store));
        let result = store.commit_snapshot(SnapshotContents::new(), None).await;
        assert!(matches!(result, Err(CoreError::Validation(_))));
        assert_eq!(count_files(&documents_dir(&store)), before);
        assert_eq!(store.current_snapshot().await, None);
    }

    #[tokio::test]
    async fn carrying_the_same_document_over_twice_is_rejected() {
        let (_dir, store) = open_temp().await;
        let first = store
            .commit_snapshot(
                SnapshotContents::new().with_new_document(draft(serde_json::json!({"n": 1}))),
                None,
            )
            .await
            .unwrap();
        let id = first.new_document_ids[0];

        let result = store
            .commit_snapshot(
                SnapshotContents::new()
                    .with_carried_over(id)
                    .with_carried_over(id),
                Some(first.receipt.snapshot_id),
            )
            .await;
        assert!(matches!(result, Err(CoreError::Validation(_))));
        assert_eq!(
            store.current_snapshot().await,
            Some(first.receipt.snapshot_id)
        );
    }

    #[tokio::test]
    async fn carrying_over_a_nonexistent_document_is_rejected_and_writes_nothing() {
        let (_dir, store) = open_temp().await;
        let before = count_files(&documents_dir(&store));

        let result = store
            .commit_snapshot(
                SnapshotContents::new()
                    .with_new_document(draft(serde_json::json!({"would": "be orphaned"})))
                    .with_carried_over(DocumentId::new()), // never committed anywhere
                None,
            )
            .await;

        assert!(matches!(result, Err(CoreError::Validation(_))));
        // All-or-nothing on the validation path: the *new* Document must not
        // have been written either, so there is no orphan to clean up.
        assert_eq!(count_files(&documents_dir(&store)), before);
        assert_eq!(store.current_snapshot().await, None);
    }

    #[tokio::test]
    async fn stale_parent_conflicts_for_a_multi_document_commit() {
        let (_dir, store) = open_temp().await;
        store
            .commit_snapshot(
                SnapshotContents::new().with_new_document(draft(serde_json::json!({"n": 1}))),
                None,
            )
            .await
            .unwrap();

        let stale = store
            .commit_snapshot(
                SnapshotContents::new()
                    .with_new_document(draft(serde_json::json!({"n": 2})))
                    .with_new_document(draft(serde_json::json!({"n": 3}))),
                None, // HEAD is no longer None
            )
            .await;
        assert!(matches!(stale, Err(CoreError::Conflict(_))));
    }

    #[tokio::test]
    async fn read_snapshot_fails_closed_for_an_unknown_id() {
        let (_dir, store) = open_temp().await;
        let result = store.read_snapshot(SnapshotId::new()).await;
        assert!(matches!(
            result,
            Err(CoreError::Storage(StorageError::NotFound { .. }))
        ));
    }

    #[tokio::test]
    async fn read_snapshot_detects_a_record_stored_under_the_wrong_id() {
        let (_dir, store) = open_temp().await;
        let committed = store
            .commit_snapshot(
                SnapshotContents::new().with_new_document(draft(serde_json::json!({"n": 1}))),
                None,
            )
            .await
            .unwrap();

        // Copy a genuine record's bytes to the path of a *different* id.
        let genuine = tokio::fs::read(store.snapshot_path(committed.receipt.snapshot_id))
            .await
            .unwrap();
        let other = SnapshotId::new();
        tokio::fs::write(store.snapshot_path(other), genuine)
            .await
            .unwrap();

        let result = store.read_snapshot(other).await;
        assert!(matches!(result, Err(CoreError::Integrity(_))));
    }

    #[tokio::test]
    async fn read_snapshot_detects_a_corrupt_record() {
        let (_dir, store) = open_temp().await;
        let committed = store
            .commit_snapshot(
                SnapshotContents::new().with_new_document(draft(serde_json::json!({"n": 1}))),
                None,
            )
            .await
            .unwrap();
        tokio::fs::write(
            store.snapshot_path(committed.receipt.snapshot_id),
            b"{ not json",
        )
        .await
        .unwrap();

        let result = store.read_snapshot(committed.receipt.snapshot_id).await;
        assert!(matches!(result, Err(CoreError::Integrity(_))));
    }

    #[tokio::test]
    async fn legacy_document_committed_log_entries_still_reconstruct_head() {
        // Command Log v1 must replay in later versions (CORE-LAW-016): an
        // entry written by the pre-multi-Document `commit` (kind
        // "document_committed", singular `document_id`) must still yield HEAD.
        let dir = tempfile::tempdir().unwrap();
        let log = Arc::new(
            FileCommandLog::open(dir.path().join("command.log"))
                .await
                .unwrap(),
        );
        let legacy_snapshot = SnapshotId::new();
        let (command_id, _) = log
            .append_prepared(
                serde_json::json!({
                    "kind": "document_committed",
                    "document_id": DocumentId::new().to_string(),
                    "snapshot_id": legacy_snapshot.to_string(),
                    "schema_version": 1,
                }),
                None,
            )
            .await
            .unwrap();
        log.mark_committed(command_id).await.unwrap();

        let store = LocalDocumentStore::open(dir.path().join("storage"), log)
            .await
            .unwrap();
        assert_eq!(store.current_snapshot().await, Some(legacy_snapshot));
    }

    // ---- fault injection at the commit protocol's two durable log steps ----

    struct FaultyLog {
        inner: Arc<FileCommandLog>,
        fail_prepare: std::sync::atomic::AtomicBool,
        fail_commit: std::sync::atomic::AtomicBool,
    }

    impl FaultyLog {
        fn injected() -> CoreError {
            CoreError::Storage(StorageError::Io {
                reason: "injected test fault".to_string(),
            })
        }
    }

    #[async_trait::async_trait]
    impl CommandLog for FaultyLog {
        async fn append_prepared(
            &self,
            intent: serde_json::Value,
            expected_parent: Option<SnapshotId>,
        ) -> Result<(CommandId, u64), CoreError> {
            if self.fail_prepare.load(std::sync::atomic::Ordering::SeqCst) {
                return Err(Self::injected());
            }
            self.inner.append_prepared(intent, expected_parent).await
        }

        async fn mark_committed(&self, command_id: CommandId) -> Result<(), CoreError> {
            if self.fail_commit.load(std::sync::atomic::Ordering::SeqCst) {
                return Err(Self::injected());
            }
            self.inner.mark_committed(command_id).await
        }

        async fn read_committed(
            &self,
        ) -> Result<Vec<dataforge_command_log::CommandLogEntry>, CoreError> {
            self.inner.read_committed().await
        }
    }

    async fn open_faulty() -> (tempfile::TempDir, Arc<FaultyLog>, LocalDocumentStore) {
        let dir = tempfile::tempdir().unwrap();
        let inner = Arc::new(
            FileCommandLog::open(dir.path().join("command.log"))
                .await
                .unwrap(),
        );
        let faulty = Arc::new(FaultyLog {
            inner,
            fail_prepare: std::sync::atomic::AtomicBool::new(false),
            fail_commit: std::sync::atomic::AtomicBool::new(false),
        });
        let store = LocalDocumentStore::open(dir.path().join("storage"), faulty.clone())
            .await
            .unwrap();
        (dir, faulty, store)
    }

    fn two_new_documents() -> SnapshotContents {
        SnapshotContents::new()
            .with_new_document(draft(serde_json::json!({"n": 1})))
            .with_new_document(draft(serde_json::json!({"n": 2})))
    }

    #[tokio::test]
    async fn a_failure_at_the_commit_marker_leaves_no_visible_snapshot_and_the_store_recovers() {
        use std::sync::atomic::Ordering;
        let (_dir, faulty, store) = open_faulty().await;

        // Crash window: Documents and Snapshot record are durably on disk,
        // the Command Log entry is prepared, but never marked committed.
        faulty.fail_commit.store(true, Ordering::SeqCst);
        let failed = store.commit_snapshot(two_new_documents(), None).await;
        assert!(failed.is_err());

        assert_eq!(
            store.current_snapshot().await,
            None,
            "in-memory HEAD must not advance"
        );
        assert_eq!(
            count_files(&documents_dir(&store)),
            2,
            "the orphaned Document files exist on disk — and are unreferenced"
        );
        // A restart must agree: HEAD is reconstructed from *committed* log
        // entries only, so the orphans stay invisible.
        let reopened = LocalDocumentStore::open(_dir.path().join("storage"), faulty.clone())
            .await
            .unwrap();
        assert_eq!(reopened.current_snapshot().await, None);

        // The fault was transient: the same store commits fine afterwards,
        // from the same (unchanged) parent.
        faulty.fail_commit.store(false, Ordering::SeqCst);
        let recovered = store
            .commit_snapshot(two_new_documents(), None)
            .await
            .unwrap();
        assert_eq!(
            store.current_snapshot().await,
            Some(recovered.receipt.snapshot_id)
        );
    }

    #[tokio::test]
    async fn a_failure_at_the_prepare_step_leaves_no_visible_snapshot() {
        use std::sync::atomic::Ordering;
        let (_dir, faulty, store) = open_faulty().await;

        faulty.fail_prepare.store(true, Ordering::SeqCst);
        let failed = store.commit_snapshot(two_new_documents(), None).await;
        assert!(failed.is_err());
        assert_eq!(store.current_snapshot().await, None);

        faulty.fail_prepare.store(false, Ordering::SeqCst);
        let reopened = LocalDocumentStore::open(_dir.path().join("storage"), faulty.clone())
            .await
            .unwrap();
        assert_eq!(reopened.current_snapshot().await, None);
    }
}
