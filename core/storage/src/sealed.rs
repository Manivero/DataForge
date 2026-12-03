//! Self-validating JSON files: the on-disk shape of a Document, and the one
//! durable way to write any storage file.
//!
//! A *sealed* file is `{"schema_version", "content_digest", "payload"}`
//! (`docs/05_CORE_ENGINE.md` §2.3): the payload's canonical bytes are hashed
//! with BLAKE3 when the file is sealed and re-hashed whenever it is read, so
//! corruption is detected instead of served. [`LocalDocumentStore`] stores
//! every Document this way; higher layers that keep *mutable* state files of
//! their own (e.g. the Workspace State Document, `docs/12_PROJECT_SYSTEM.md`
//! §4.4) use it too, so there is exactly one definition of "a
//! self-validating Document file" and exactly one implementation of
//! "publish atomically or not at all" (CORE-INVARIANT-018) — a durability fix
//! such as TECH-DEBT-005 lands everywhere at once.
//!
//! [`write_atomically`] never overwrites in place (`docs/02_ARCHITECTURE.md`
//! CONSTRAINT-019): it writes a sibling temp file, fsyncs it, then renames it
//! over the destination. A reader sees the whole old file or the whole new
//! file, never a mixture. If anything fails the temp file is removed
//! (best-effort), so repeated failures — a full disk, say — do not each leave
//! a partial file behind.
//!
//! The byte-for-byte format is pinned by a golden test: existing Bundles must
//! stay readable (CORE-LAW-016, CORE-LAW-025).
//!
//! [`LocalDocumentStore`]: crate::LocalDocumentStore

use std::path::Path;

use dataforge_common::ContentDigest;
use dataforge_data_model::error::{IntegrityViolation, StorageError};
use dataforge_data_model::CoreError;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncWriteExt;

use crate::io_util::{fsync_dir_best_effort, io_err};

/// A payload together with the schema version and digest that make it
/// self-validating.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SealedFile {
    /// The owner's schema version for `payload`.
    pub schema_version: u32,
    /// BLAKE3 of the payload's canonical JSON bytes.
    pub content_digest: ContentDigest,
    /// The owner-defined content.
    pub payload: serde_json::Value,
}

impl SealedFile {
    /// Seals `payload`, computing its digest.
    ///
    /// # Errors
    /// [`CoreError::Storage`] if the payload cannot be serialized (not
    /// reachable for a `serde_json::Value`, but never a panic).
    pub fn seal(schema_version: u32, payload: serde_json::Value) -> Result<Self, CoreError> {
        let content_digest = canonical_digest(&payload, "serializing document payload")?;
        Ok(Self {
            schema_version,
            content_digest,
            payload,
        })
    }

    /// The exact bytes written to disk.
    ///
    /// # Errors
    /// [`CoreError::Storage`] if serialization fails.
    pub fn to_bytes(&self) -> Result<Vec<u8>, CoreError> {
        serde_json::to_vec(self).map_err(|e| io_err("serializing document envelope", &e))
    }

    /// Parses bytes read from disk. Does **not** check the digest — call
    /// [`verify`](Self::verify); [`read_file`] does both-or-neither deliberately
    /// separately so callers that want degraded access to a damaged file
    /// (`open_read_only`) can skip verification explicitly.
    ///
    /// # Errors
    /// [`CoreError::Integrity`] if the bytes are not a valid envelope.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, CoreError> {
        serde_json::from_slice(bytes).map_err(|e| {
            IntegrityViolation::new(format!("document envelope is not valid JSON: {e}")).into()
        })
    }

    /// Re-hashes the payload and compares it with the recorded digest.
    ///
    /// `entity` names what is being verified (a Document id, a file name…)
    /// and is attached to the error. It must be non-sensitive: no paths, no
    /// user content.
    ///
    /// # Errors
    /// [`CoreError::Integrity`] carrying the expected and actual digests on
    /// mismatch.
    pub fn verify(&self, entity: &str) -> Result<(), CoreError> {
        let actual = canonical_digest(&self.payload, "re-serializing payload")?;
        if actual != self.content_digest {
            return Err(IntegrityViolation::new(
                "document content does not match its recorded digest",
            )
            .with_entity(entity.to_owned())
            .with_expected_digest(self.content_digest.to_hex())
            .with_actual_digest(actual.to_hex())
            .into());
        }
        Ok(())
    }
}

fn canonical_digest(
    payload: &serde_json::Value,
    context: &str,
) -> Result<ContentDigest, CoreError> {
    let canonical = serde_json::to_vec(payload).map_err(|e| io_err(context, &e))?;
    Ok(ContentDigest::of(&canonical))
}

/// Reads and parses a sealed file (without verifying its digest — see
/// [`SealedFile::from_bytes`]).
///
/// # Errors
/// - [`StorageError::NotFound`] (naming only the *file name*, never the
///   directory) if it does not exist.
/// - [`CoreError::Integrity`] if it is not a valid envelope.
/// - [`CoreError::Storage`] on other I/O failure.
pub async fn read_file(path: &Path) -> Result<SealedFile, CoreError> {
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
    SealedFile::from_bytes(&bytes)
}

/// Seals `payload` and publishes it at `path` with [`write_atomically`].
///
/// # Errors
/// As for [`SealedFile::seal`], [`SealedFile::to_bytes`] and
/// [`write_atomically`].
pub async fn write_file(
    path: &Path,
    schema_version: u32,
    payload: serde_json::Value,
) -> Result<(), CoreError> {
    let sealed = SealedFile::seal(schema_version, payload)?;
    write_atomically(path, &sealed.to_bytes()?).await
}

/// Writes `bytes` to `final_path` atomically: a sibling temp file is written
/// and fsynced, then renamed over the destination, then the directory is
/// fsynced (best-effort, TECH-DEBT-005). On any failure the temp file is
/// removed (best-effort) and the destination is untouched.
///
/// # Errors
/// [`CoreError::Storage`] on I/O failure.
pub async fn write_atomically(final_path: &Path, bytes: &[u8]) -> Result<(), CoreError> {
    let temp_path = final_path.with_extension(format!("tmp-{}", uuid::Uuid::new_v4()));
    let published = write_temp_then_rename(&temp_path, final_path, bytes).await;
    if published.is_err() {
        // Must not mask the original error.
        let _ = tokio::fs::remove_file(&temp_path).await;
    } else if let Some(parent) = final_path.parent() {
        fsync_dir_best_effort(parent).await;
    }
    published
}

async fn write_temp_then_rename(
    temp_path: &Path,
    final_path: &Path,
    bytes: &[u8],
) -> Result<(), CoreError> {
    {
        let mut file = tokio::fs::File::create(temp_path)
            .await
            .map_err(|e| io_err("creating temp file", &e))?;
        file.write_all(bytes)
            .await
            .map_err(|e| io_err("writing temp file", &e))?;
        file.sync_data()
            .await
            .map_err(|e| io_err("fsyncing temp file", &e))?;
    }
    tokio::fs::rename(temp_path, final_path)
        .await
        .map_err(|e| io_err("publishing file (rename)", &e))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Captured from the implementation that existed *before* this module
    /// was extracted (a Document committed by `LocalDocumentStore`). If this
    /// ever changes, every existing Bundle is unreadable.
    const GOLDEN: &str = r#"{"schema_version":3,"content_digest":"595eddc6a7da4effcb1d75c8b83f227233e3a59c5d110e2a280d5cfc1cea9cde","payload":{"a":1,"b":[true,null,"é"],"z":{"k":2.5}}}"#;

    const GOLDEN_DIGEST: &str = "595eddc6a7da4effcb1d75c8b83f227233e3a59c5d110e2a280d5cfc1cea9cde";

    fn golden_payload() -> serde_json::Value {
        json!({"a": 1, "b": [true, null, "é"], "z": {"k": 2.5}})
    }

    #[test]
    fn sealed_bytes_match_the_pre_extraction_format_exactly() {
        let sealed = SealedFile::seal(3, golden_payload()).unwrap();
        assert_eq!(sealed.to_bytes().unwrap(), GOLDEN.as_bytes());
    }

    #[test]
    fn the_golden_file_parses_and_verifies() {
        let sealed = SealedFile::from_bytes(GOLDEN.as_bytes()).unwrap();
        assert_eq!(sealed.schema_version, 3);
        assert_eq!(sealed.payload, golden_payload());
        sealed.verify("golden").unwrap();
    }

    #[test]
    fn a_changed_payload_is_detected_with_both_digests() {
        let mut sealed = SealedFile::from_bytes(GOLDEN.as_bytes()).unwrap();
        sealed.payload = json!({"a": 2});
        let err = sealed.verify("doc-7").unwrap_err();
        // The entity and digests travel as structured fields (Display shows
        // only the redacted message), so assert on the fields themselves.
        assert!(
            matches!(
                &err,
                CoreError::Integrity(v)
                    if v.entity.as_deref() == Some("doc-7")
                        && v.expected_digest.as_deref() == Some(GOLDEN_DIGEST)
                        && v.actual_digest.is_some()
                        && v.actual_digest != v.expected_digest
            ),
            "got {err:?}"
        );
    }

    #[test]
    fn garbage_bytes_are_an_integrity_violation_not_a_panic() {
        for bad in [
            &b""[..],
            b"{ not json",
            b"[1,2,3]",
            b"{\"schema_version\":1}",
        ] {
            let err = SealedFile::from_bytes(bad).unwrap_err();
            assert!(matches!(err, CoreError::Integrity(_)), "{bad:?} -> {err:?}");
        }
    }

    #[tokio::test]
    async fn write_then_read_round_trips_and_verifies() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.json");
        write_file(&path, 5, golden_payload()).await.unwrap();
        let back = read_file(&path).await.unwrap();
        assert_eq!(back.schema_version, 5);
        back.verify("x").unwrap();
        assert_eq!(back.payload, golden_payload());
    }

    #[tokio::test]
    async fn overwriting_replaces_the_whole_file_and_leaves_no_temp() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        write_atomically(&path, b"the first, much longer, content")
            .await
            .unwrap();
        write_atomically(&path, b"short").await.unwrap();
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"short",
            "no tail of the old content"
        );
        let names: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            vec!["state.json".to_owned()],
            "temp file left behind"
        );
    }

    #[tokio::test]
    async fn a_failed_publish_removes_its_temp_file_and_keeps_the_destination() {
        let dir = tempfile::tempdir().unwrap();
        // Renaming a file over a non-empty directory fails on every OS.
        let target = dir.path().join("target");
        std::fs::create_dir_all(target.join("inside")).unwrap();
        let err = write_atomically(&target, b"data").await.unwrap_err();
        assert!(matches!(err, CoreError::Storage(_)), "got {err:?}");
        let names: Vec<_> = std::fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            vec!["target".to_owned()],
            "orphan temp file: {names:?}"
        );
        assert!(
            target.join("inside").is_dir(),
            "destination must be untouched"
        );
    }

    #[tokio::test]
    async fn read_of_a_missing_file_names_the_file_but_never_the_directory() {
        let dir = tempfile::tempdir().unwrap();
        let err = read_file(&dir.path().join("ghost.json")).await.unwrap_err();
        assert!(
            matches!(
                &err,
                CoreError::Storage(StorageError::NotFound { resource }) if resource == "ghost.json"
            ),
            "got {err:?}"
        );
        let text = format!("{err} / {err:?}");
        assert!(!text.contains(dir.path().to_str().unwrap()), "{text}");
    }
}
