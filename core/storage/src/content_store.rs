//! Content-addressed blob storage.

use std::path::{Path, PathBuf};

use async_trait::async_trait;
use dataforge_common::ContentDigest;
use dataforge_data_model::error::StorageError;
use dataforge_data_model::CoreError;
use tokio::io::AsyncWriteExt;

use crate::byte_view::{ByteRange, ByteView};
use crate::io_util::{fsync_dir_best_effort, io_err};

/// Bytes durably written to a temporary location but not yet published
/// under their content-addressed final path. Produced by
/// [`ContentStore::stage`], consumed by [`ContentStore::commit`].
#[derive(Debug)]
pub struct StagedSlice {
    digest: ContentDigest,
    len: u64,
    temp_path: PathBuf,
}

impl StagedSlice {
    /// The digest the committed slice will have.
    #[must_use]
    pub const fn digest(&self) -> ContentDigest {
        self.digest
    }

    /// The byte length the committed slice will have.
    #[must_use]
    pub const fn len(&self) -> u64 {
        self.len
    }

    /// Whether the staged content is empty.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
}

/// A reference to durably committed, content-addressed bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DataSliceRef {
    /// The committed content's digest.
    pub digest: ContentDigest,
    /// The committed content's byte length.
    pub len: u64,
}

/// Content-addressed, immutable blob storage.
///
/// Per `docs/05_CORE_ENGINE.md` §3, a two-phase `stage` → `commit`
/// contract. Committing a digest that already exists is a deduplicating
/// no-op, not a second copy on disk or an error.
///
/// **Scope note (this milestone):** `stage` takes an in-memory `&[u8]`
/// rather than the streaming `ByteStream` the normative signature uses —
/// see `TECH_DEBT.md` TECH-DEBT-006. `read`, by contrast, *is* implemented
/// via memory-mapping (GOAL-008): that guarantee doesn't need a streaming
/// producer to be correct.
#[async_trait]
pub trait ContentStore: Send + Sync {
    /// Durably writes `bytes` to a temporary location and computes their
    /// digest.
    ///
    /// # Errors
    /// Returns [`CoreError::Storage`] on any I/O failure.
    async fn stage(&self, bytes: &[u8]) -> Result<StagedSlice, CoreError>;

    /// Atomically publishes previously staged bytes under their
    /// content-addressed final path. Deduplicates automatically.
    ///
    /// # Errors
    /// Returns [`CoreError::Storage`] on any I/O failure.
    async fn commit(&self, staged: StagedSlice) -> Result<DataSliceRef, CoreError>;

    /// Reads `range` of the blob identified by `digest`, via a read-only
    /// memory map — the full blob is never loaded to serve a partial read.
    ///
    /// # Errors
    /// Returns [`CoreError::Storage`] (`StorageError::NotFound`) if no blob
    /// with `digest` is committed, or [`CoreError::Integrity`] if the
    /// stored bytes no longer match `digest`.
    async fn read(&self, digest: ContentDigest, range: ByteRange) -> Result<ByteView, CoreError>;
}

/// A [`ContentStore`] backed by the local filesystem:
/// `<root>/objects/<first-2-hex-chars>/<full-64-hex-digest>`.
pub struct LocalContentStore {
    root: PathBuf,
}

impl LocalContentStore {
    /// Opens (creating if necessary) a content store rooted at `root`.
    ///
    /// # Errors
    /// Returns [`CoreError::Storage`] if required subdirectories cannot be
    /// created.
    pub async fn open(root: impl AsRef<Path>) -> Result<Self, CoreError> {
        let root = root.as_ref().to_path_buf();
        tokio::fs::create_dir_all(root.join("objects"))
            .await
            .map_err(|e| io_err("creating objects directory", &e))?;
        tokio::fs::create_dir_all(root.join("tmp"))
            .await
            .map_err(|e| io_err("creating tmp directory", &e))?;
        Ok(Self { root })
    }

    fn object_path(&self, digest: ContentDigest) -> PathBuf {
        let hex = digest.to_hex();
        self.root.join("objects").join(&hex[0..2]).join(&hex)
    }
}

#[async_trait]
impl ContentStore for LocalContentStore {
    async fn stage(&self, bytes: &[u8]) -> Result<StagedSlice, CoreError> {
        let digest = ContentDigest::of(bytes);
        let temp_path = self
            .root
            .join("tmp")
            .join(format!("{}.tmp", uuid::Uuid::new_v4()));
        let mut file = tokio::fs::File::create(&temp_path)
            .await
            .map_err(|e| io_err("creating temp file", &e))?;
        file.write_all(bytes)
            .await
            .map_err(|e| io_err("writing temp file", &e))?;
        file.sync_data()
            .await
            .map_err(|e| io_err("fsyncing temp file", &e))?;
        Ok(StagedSlice {
            digest,
            len: bytes.len() as u64,
            temp_path,
        })
    }

    async fn commit(&self, staged: StagedSlice) -> Result<DataSliceRef, CoreError> {
        let final_path = self.object_path(staged.digest);
        if tokio::fs::try_exists(&final_path)
            .await
            .map_err(|e| io_err("checking existing object", &e))?
        {
            let _ = tokio::fs::remove_file(&staged.temp_path).await;
            return Ok(DataSliceRef {
                digest: staged.digest,
                len: staged.len,
            });
        }
        if let Some(parent) = final_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| io_err("creating object fan-out directory", &e))?;
        }
        tokio::fs::rename(&staged.temp_path, &final_path)
            .await
            .map_err(|e| io_err("publishing object (rename)", &e))?;
        if let Some(parent) = final_path.parent() {
            fsync_dir_best_effort(parent).await;
        }
        Ok(DataSliceRef {
            digest: staged.digest,
            len: staged.len,
        })
    }

    async fn read(&self, digest: ContentDigest, range: ByteRange) -> Result<ByteView, CoreError> {
        let path = self.object_path(digest);
        let std_file = std::fs::File::open(&path).map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                StorageError::NotFound {
                    resource: digest.to_hex(),
                }
                .into()
            } else {
                io_err("opening object for read", &e)
            }
        })?;

        // SAFETY: `path` is a file inside this store's own `objects/`
        // directory, written exactly once (content-addressed, immutable
        // after commit — CORE-LAW-018) and never reopened for writing
        // afterward, so the mapping is never invalidated by a concurrent
        // write from this process.
        let mmap = unsafe { memmap2::Mmap::map(&std_file) }
            .map_err(|e| io_err("memory-mapping object", &e))?;

        let file_len = mmap.len() as u64;
        let end = range.end.min(file_len);
        let start = range.start.min(end);

        let expected = ContentDigest::of(&mmap[..]);
        if expected != digest {
            return Err(dataforge_data_model::error::IntegrityViolation::new(
                "stored object content does not match its own content-addressed digest",
            )
            .with_entity(digest.to_hex())
            .with_expected_digest(digest.to_hex())
            .with_actual_digest(expected.to_hex())
            .into());
        }

        Ok(ByteView::Mapped {
            mmap: std::sync::Arc::new(mmap),
            start: start as usize,
            end: end as usize,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    async fn open_temp() -> (tempfile::TempDir, LocalContentStore) {
        let dir = tempfile::tempdir().unwrap();
        let store = LocalContentStore::open(dir.path()).await.unwrap();
        (dir, store)
    }

    #[tokio::test]
    async fn stage_then_commit_then_read_round_trips() {
        let (_dir, store) = open_temp().await;
        let staged = store.stage(b"hello, storage").await.unwrap();
        let reference = store.commit(staged).await.unwrap();
        let view = store
            .read(reference.digest, ByteRange::full(reference.len))
            .await
            .unwrap();
        assert_eq!(view.as_slice(), b"hello, storage");
    }

    #[tokio::test]
    async fn partial_range_read_does_not_return_the_whole_blob() {
        let (_dir, store) = open_temp().await;
        let staged = store.stage(b"0123456789").await.unwrap();
        let reference = store.commit(staged).await.unwrap();
        let view = store
            .read(reference.digest, ByteRange { start: 2, end: 5 })
            .await
            .unwrap();
        assert_eq!(view.as_slice(), b"234");
    }

    #[tokio::test]
    async fn committing_identical_content_twice_deduplicates() {
        let (_dir, store) = open_temp().await;
        let a = store
            .commit(store.stage(b"same bytes").await.unwrap())
            .await
            .unwrap();
        let b = store
            .commit(store.stage(b"same bytes").await.unwrap())
            .await
            .unwrap();
        assert_eq!(a.digest, b.digest);
        assert_eq!(a.len, b.len);
    }

    #[tokio::test]
    async fn reading_an_uncommitted_digest_fails_closed_not_found() {
        let (_dir, store) = open_temp().await;
        let bogus = ContentDigest::of(b"never staged");
        let result = store.read(bogus, ByteRange::full(0)).await;
        assert!(matches!(
            result,
            Err(CoreError::Storage(StorageError::NotFound { .. }))
        ));
    }

    #[tokio::test]
    async fn on_disk_corruption_is_detected_as_integrity_error() {
        let (_dir, store) = open_temp().await;
        let reference = store
            .commit(store.stage(b"original content").await.unwrap())
            .await
            .unwrap();
        let path = store.object_path(reference.digest);
        tokio::fs::write(&path, b"corrupted!!!!!!!!").await.unwrap();
        let result = store
            .read(reference.digest, ByteRange::full(reference.len))
            .await;
        assert!(matches!(result, Err(CoreError::Integrity(_))));
    }

    #[tokio::test]
    async fn empty_content_is_a_valid_slice() {
        let (_dir, store) = open_temp().await;
        let reference = store.commit(store.stage(b"").await.unwrap()).await.unwrap();
        assert_eq!(reference.len, 0);
        assert_eq!(reference.digest, ContentDigest::of(b""));
    }
}
