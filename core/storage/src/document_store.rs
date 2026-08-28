//! Document storage and the write-ahead commit protocol.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use async_trait::async_trait;
use dataforge_command_log::CommandLog;
use dataforge_common::{ContentDigest, UtcTimestamp};
use dataforge_data_model::error::{IntegrityViolation, StorageError};
use dataforge_data_model::{CommandId, CoreError, DocumentId, SnapshotId};
use tokio::io::AsyncWriteExt;
use tokio::sync::Mutex;

use crate::io_util::{fsync_dir_best_effort, io_err};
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

#[derive(serde::Serialize, serde::Deserialize)]
struct DocumentEnvelope {
    schema_version: u32,
    content_digest: ContentDigest,
    payload: serde_json::Value,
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
        let last_document_commit = committed
            .iter()
            .rev()
            .find(|e| e.intent.get("kind").and_then(|k| k.as_str()) == Some("document_committed"));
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

    async fn write_atomically(&self, final_path: &Path, bytes: &[u8]) -> Result<(), CoreError> {
        let temp_path = final_path.with_extension(format!("tmp-{}", uuid::Uuid::new_v4()));
        {
            let mut file = tokio::fs::File::create(&temp_path)
                .await
                .map_err(|e| io_err("creating temp file", &e))?;
            file.write_all(bytes)
                .await
                .map_err(|e| io_err("writing temp file", &e))?;
            file.sync_data()
                .await
                .map_err(|e| io_err("fsyncing temp file", &e))?;
        }
        tokio::fs::rename(&temp_path, final_path)
            .await
            .map_err(|e| io_err("publishing file (rename)", &e))?;
        if let Some(parent) = final_path.parent() {
            fsync_dir_best_effort(parent).await;
        }
        Ok(())
    }

    async fn read_envelope(&self, path: &Path) -> Result<DocumentEnvelope, CoreError> {
        let bytes = tokio::fs::read(path).await.map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                StorageError::NotFound {
                    resource: path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                }
                .into()
            } else {
                io_err("reading document", &e)
            }
        })?;
        serde_json::from_slice(&bytes).map_err(|e| {
            IntegrityViolation::new(format!("document envelope is not valid JSON: {e}")).into()
        })
    }
}

#[async_trait]
impl DocumentStore for LocalDocumentStore {
    async fn read(&self, id: DocumentId) -> Result<VerifiedDocument, CoreError> {
        let envelope = self.read_envelope(&self.document_path(id)).await?;
        let canonical = serde_json::to_vec(&envelope.payload)
            .map_err(|e| io_err("re-serializing payload", &e))?;
        let actual_digest = ContentDigest::of(&canonical);
        if actual_digest != envelope.content_digest {
            return Err(IntegrityViolation::new(
                "document content does not match its recorded digest",
            )
            .with_entity(id.to_string())
            .with_expected_digest(envelope.content_digest.to_hex())
            .with_actual_digest(actual_digest.to_hex())
            .into());
        }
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
        let mut head = self.head.lock().await;
        if *head != expected_parent {
            return Err(dataforge_data_model::error::Conflict::new(
                expected_parent.map(|s| s.to_string()),
                head.map(|s| s.to_string()),
            )
            .into());
        }

        let document_id = DocumentId::new();
        let canonical_payload = serde_json::to_vec(&draft.payload)
            .map_err(|e| io_err("serializing document payload", &e))?;
        let content_digest = ContentDigest::of(&canonical_payload);

        let envelope = DocumentEnvelope {
            schema_version: draft.schema_version,
            content_digest,
            payload: draft.payload,
        };
        let envelope_bytes = serde_json::to_vec(&envelope)
            .map_err(|e| io_err("serializing document envelope", &e))?;
        self.write_atomically(&self.document_path(document_id), &envelope_bytes)
            .await?;

        let snapshot_id = SnapshotId::new();
        let snapshot = SnapshotRecord {
            id: snapshot_id,
            parent: *head,
            document_ids: vec![document_id],
            created_at: UtcTimestamp::now(),
        };
        let snapshot_bytes =
            serde_json::to_vec(&snapshot).map_err(|e| io_err("serializing snapshot", &e))?;
        self.write_atomically(&self.snapshot_path(snapshot_id), &snapshot_bytes)
            .await?;

        let intent = serde_json::json!({
            "kind": "document_committed",
            "document_id": document_id.to_string(),
            "snapshot_id": snapshot_id.to_string(),
            "schema_version": envelope.schema_version,
        });
        let (command_id, _sequence_number) = self
            .command_log
            .append_prepared(intent, expected_parent)
            .await?;
        self.command_log.mark_committed(command_id).await?;

        *head = Some(snapshot_id);

        Ok(CommitReceipt {
            command_id,
            snapshot_id,
            committed_at: UtcTimestamp::now(),
        })
    }

    async fn open_read_only(
        &self,
        id: DocumentId,
        reason: IntegrityViolation,
    ) -> Result<VerifiedDocument, CoreError> {
        let _ = reason; // accepted for the caller's own diagnostics
        let envelope = self.read_envelope(&self.document_path(id)).await?;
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
        let mut envelope: DocumentEnvelope =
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
}
