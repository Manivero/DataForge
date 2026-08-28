//! The [`CommandLog`] trait and a durable file-backed implementation.

use std::path::{Path, PathBuf};

use async_trait::async_trait;
use dataforge_common::UtcTimestamp;
use dataforge_data_model::error::StorageError;
use dataforge_data_model::{CommandId, CoreError, SnapshotId};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt};
use tokio::sync::Mutex;

use crate::entry::CommandLogEntry;

/// An append-only, two-phase (prepared → committed) log of Commands.
///
/// Per `docs/08_PLATFORM_GOVERNANCE.md` §4.1, only fully committed records
/// are applied on recovery. [`CommandLog::append_prepared`] records intent
/// durably *before* the caller's side effect happens;
/// [`CommandLog::mark_committed`] confirms it completed. A crash between the
/// two leaves a prepared-but-uncommitted entry, which
/// [`CommandLog::read_committed`] correctly excludes (CORE-INVARIANT-009:
/// append-only; "committed" is a *new* appended entry, never an edit).
#[async_trait]
pub trait CommandLog: Send + Sync {
    /// Durably appends a new entry in the "prepared" state, returning its
    /// [`CommandId`] and strictly monotonic, gap-free `sequence_number`
    /// (CORE-INVARIANT-003) — gap-free across restarts too.
    ///
    /// # Errors
    /// Returns [`CoreError::Storage`] on any I/O failure.
    async fn append_prepared(
        &self,
        intent: serde_json::Value,
        expected_parent: Option<SnapshotId>,
    ) -> Result<(CommandId, u64), CoreError>;

    /// Durably records that a previously prepared entry's side effect
    /// completed. Idempotent.
    ///
    /// # Errors
    /// Returns [`CoreError::Storage`] (`StorageError::NotFound`) if
    /// `command_id` was never prepared, or on any I/O failure.
    async fn mark_committed(&self, command_id: CommandId) -> Result<(), CoreError>;

    /// Returns every committed entry, in `sequence_number` order. A
    /// prepared entry with no matching commit record is excluded.
    ///
    /// # Errors
    /// Returns [`CoreError::Storage`] on any I/O failure.
    async fn read_committed(&self) -> Result<Vec<CommandLogEntry>, CoreError>;
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum RawRecord {
    Prepared {
        command_id: CommandId,
        sequence_number: u64,
        timestamp: UtcTimestamp,
        intent: serde_json::Value,
        expected_parent: Option<SnapshotId>,
    },
    Committed {
        command_id: CommandId,
        timestamp: UtcTimestamp,
    },
}

/// A [`CommandLog`] backed by a single append-only JSONL file. Every append
/// calls `sync_data()` before returning — a successful return is a
/// durability guarantee, not just a buffered-write guarantee.
pub struct FileCommandLog {
    path: PathBuf,
    state: Mutex<LogState>,
}

struct LogState {
    file: tokio::fs::File,
    next_sequence_number: u64,
}

impl FileCommandLog {
    /// Opens the log at `path`, creating it if necessary. Reconstructs
    /// `next_sequence_number` by scanning any existing content, so sequence
    /// numbers stay gap-free across process restarts.
    ///
    /// # Errors
    /// Returns [`CoreError::Storage`] if the file cannot be opened, or
    /// [`CoreError::Integrity`] if an existing file contains an unparseable
    /// line.
    pub async fn open(path: impl AsRef<Path>) -> Result<Self, CoreError> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| io_error("creating parent directory", &e))?;
        }
        let next_sequence_number = Self::scan_max_sequence_number(&path).await? + 1;
        let file = tokio::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .await
            .map_err(|e| io_error("opening command log", &e))?;
        Ok(Self {
            path,
            state: Mutex::new(LogState {
                file,
                next_sequence_number,
            }),
        })
    }

    async fn scan_max_sequence_number(path: &Path) -> Result<u64, CoreError> {
        if !path.exists() {
            return Ok(0);
        }
        let mut max_seen = 0u64;
        for record in read_all_records(path).await? {
            if let RawRecord::Prepared {
                sequence_number, ..
            } = record
            {
                max_seen = max_seen.max(sequence_number);
            }
        }
        Ok(max_seen)
    }

    async fn append_line(state: &mut LogState, record: &RawRecord) -> Result<(), CoreError> {
        let mut line = serde_json::to_vec(record)
            .map_err(|e| io_error("serializing command log record", &e))?;
        line.push(b'\n');
        state
            .file
            .write_all(&line)
            .await
            .map_err(|e| io_error("appending to command log", &e))?;
        state
            .file
            .sync_data()
            .await
            .map_err(|e| io_error("fsyncing command log", &e))?;
        Ok(())
    }
}

#[async_trait]
impl CommandLog for FileCommandLog {
    async fn append_prepared(
        &self,
        intent: serde_json::Value,
        expected_parent: Option<SnapshotId>,
    ) -> Result<(CommandId, u64), CoreError> {
        let mut state = self.state.lock().await;
        let command_id = CommandId::new();
        let sequence_number = state.next_sequence_number;
        let record = RawRecord::Prepared {
            command_id,
            sequence_number,
            timestamp: UtcTimestamp::now(),
            intent,
            expected_parent,
        };
        Self::append_line(&mut state, &record).await?;
        state.next_sequence_number += 1;
        Ok((command_id, sequence_number))
    }

    async fn mark_committed(&self, command_id: CommandId) -> Result<(), CoreError> {
        let records = read_all_records(&self.path).await?;
        let was_prepared = records
            .iter()
            .any(|r| matches!(r, RawRecord::Prepared { command_id: id, .. } if *id == command_id));
        if !was_prepared {
            return Err(StorageError::NotFound {
                resource: command_id.to_string(),
            }
            .into());
        }
        let already_committed = records
            .iter()
            .any(|r| matches!(r, RawRecord::Committed { command_id: id, .. } if *id == command_id));
        if already_committed {
            return Ok(());
        }
        let mut state = self.state.lock().await;
        let record = RawRecord::Committed {
            command_id,
            timestamp: UtcTimestamp::now(),
        };
        Self::append_line(&mut state, &record).await
    }

    async fn read_committed(&self) -> Result<Vec<CommandLogEntry>, CoreError> {
        let records = read_all_records(&self.path).await?;
        let mut committed_ids: std::collections::BTreeSet<CommandId> =
            std::collections::BTreeSet::new();
        for record in &records {
            if let RawRecord::Committed { command_id, .. } = record {
                committed_ids.insert(*command_id);
            }
        }
        let mut entries: Vec<CommandLogEntry> = records
            .into_iter()
            .filter_map(|r| match r {
                RawRecord::Prepared {
                    command_id,
                    sequence_number,
                    timestamp,
                    intent,
                    expected_parent,
                } if committed_ids.contains(&command_id) => Some(CommandLogEntry {
                    command_id,
                    sequence_number,
                    timestamp,
                    intent,
                    expected_parent,
                }),
                _ => None,
            })
            .collect();
        entries.sort_by_key(|e| e.sequence_number);
        Ok(entries)
    }
}

async fn read_all_records(path: &Path) -> Result<Vec<RawRecord>, CoreError> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let file = tokio::fs::File::open(path)
        .await
        .map_err(|e| io_error("reading command log", &e))?;
    let mut lines = tokio::io::BufReader::new(file).lines();
    let mut out = Vec::new();
    while let Some(line) = lines
        .next_line()
        .await
        .map_err(|e| io_error("reading command log line", &e))?
    {
        if line.trim().is_empty() {
            continue;
        }
        let record: RawRecord = serde_json::from_str(&line).map_err(|e| {
            CoreError::from(
                dataforge_data_model::error::IntegrityViolation::new(format!(
                    "command log line failed to parse: {e}"
                ))
                .with_entity("command-log"),
            )
        })?;
        out.push(record);
    }
    Ok(out)
}

fn io_error(context: &str, source: &(dyn std::error::Error + 'static)) -> CoreError {
    let _ = source; // never interpolated — raw std::io::Error text may embed a path (SEC-LAW-024)
    StorageError::Io {
        reason: context.to_string(),
    }
    .into()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    async fn open_temp() -> (tempfile::TempDir, FileCommandLog) {
        let dir = tempfile::tempdir().expect("invariant: creating a temp dir never fails in CI");
        let log = FileCommandLog::open(dir.path().join("command.log"))
            .await
            .expect("invariant: opening a fresh log never fails");
        (dir, log)
    }

    #[tokio::test]
    async fn prepared_but_not_committed_is_excluded_from_read_committed() {
        let (_dir, log) = open_temp().await;
        let (id, seq) = log
            .append_prepared(serde_json::json!({"op": "test"}), None)
            .await
            .unwrap();
        assert_eq!(seq, 1);
        let committed = log.read_committed().await.unwrap();
        assert!(committed.is_empty());
        log.mark_committed(id).await.unwrap();
        let committed = log.read_committed().await.unwrap();
        assert_eq!(committed.len(), 1);
        assert_eq!(committed[0].command_id, id);
    }

    #[tokio::test]
    async fn sequence_numbers_are_monotonic_and_gap_free() {
        let (_dir, log) = open_temp().await;
        let mut seqs = Vec::new();
        for i in 0..5 {
            let (_id, seq) = log
                .append_prepared(serde_json::json!({"i": i}), None)
                .await
                .unwrap();
            seqs.push(seq);
        }
        assert_eq!(seqs, vec![1, 2, 3, 4, 5]);
    }

    #[tokio::test]
    async fn sequence_numbers_stay_gap_free_across_a_reopen() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("command.log");
        {
            let log = FileCommandLog::open(&path).await.unwrap();
            for i in 0..3 {
                log.append_prepared(serde_json::json!({"i": i}), None)
                    .await
                    .unwrap();
            }
        }
        let log = FileCommandLog::open(&path).await.unwrap();
        let (_id, seq) = log
            .append_prepared(serde_json::json!({"i": 3}), None)
            .await
            .unwrap();
        assert_eq!(seq, 4);
    }

    #[tokio::test]
    async fn mark_committed_is_idempotent() {
        let (_dir, log) = open_temp().await;
        let (id, _seq) = log
            .append_prepared(serde_json::json!({}), None)
            .await
            .unwrap();
        log.mark_committed(id).await.unwrap();
        log.mark_committed(id).await.unwrap();
        let committed = log.read_committed().await.unwrap();
        assert_eq!(committed.len(), 1);
    }

    #[tokio::test]
    async fn mark_committed_on_an_unknown_command_id_fails_closed() {
        let (_dir, log) = open_temp().await;
        let result = log.mark_committed(CommandId::new()).await;
        assert!(matches!(
            result,
            Err(CoreError::Storage(StorageError::NotFound { .. }))
        ));
    }

    #[tokio::test]
    async fn read_committed_returns_entries_in_sequence_order() {
        let (_dir, log) = open_temp().await;
        let mut ids = Vec::new();
        for i in 0..3 {
            let (id, _seq) = log
                .append_prepared(serde_json::json!({"i": i}), None)
                .await
                .unwrap();
            ids.push(id);
        }
        log.mark_committed(ids[2]).await.unwrap();
        log.mark_committed(ids[0]).await.unwrap();
        log.mark_committed(ids[1]).await.unwrap();
        let committed = log.read_committed().await.unwrap();
        let seqs: Vec<u64> = committed.iter().map(|e| e.sequence_number).collect();
        assert_eq!(seqs, vec![1, 2, 3]);
    }

    #[tokio::test]
    async fn intent_payload_round_trips_exactly() {
        let (_dir, log) = open_temp().await;
        let intent = serde_json::json!({"kind": "WorkflowCreated", "name": "тест", "n": 42});
        let (id, _seq) = log.append_prepared(intent.clone(), None).await.unwrap();
        log.mark_committed(id).await.unwrap();
        let committed = log.read_committed().await.unwrap();
        assert_eq!(committed[0].intent, intent);
    }

    #[tokio::test]
    async fn corrupt_log_line_is_reported_as_integrity_error_not_silently_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("command.log");
        tokio::fs::write(&path, b"{not valid json\n").await.unwrap();
        let result = FileCommandLog::open(&path).await;
        assert!(matches!(result, Err(CoreError::Integrity(_))));
    }
}
