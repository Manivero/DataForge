//! Size- and count-bounded file rotation.
//!
//! `docs/02_ARCHITECTURE.md` §23 requires rotation "by file size and by
//! number of retained files" — both parameters own by [`crate::LoggingConfig`],
//! not by this module, which only implements the mechanism. `tracing-appender`
//! (the ecosystem-standard crate for this) only rotates by *time*
//! (daily/hourly/never), not by size, so this module is deliberately
//! hand-rolled rather than reused — see `DECISION_LOG.md` DECISION-012.

use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// A single append-only log file that rotates itself once it would exceed
/// `max_file_bytes`, keeping at most `max_files` rotated **backup**
/// generations in addition to the active file (`<stem>.log.1` is the
/// newest backup, `<stem>.log.<max_files>` the oldest; anything older is
/// deleted) — matching the common `logrotate`/`RotatingFileHandler`
/// convention where the retention count excludes the active file itself.
pub(crate) struct SizeRotatingFile {
    base_path: PathBuf,
    max_file_bytes: u64,
    max_files: usize,
    current: File,
    current_size: u64,
}

impl SizeRotatingFile {
    /// Opens (creating if absent) the log file at `base_path`, appending to
    /// whatever is already there. `max_files` counts backup generations
    /// only (see the type's doc comment); `0` is normalized up to `1`
    /// rather than rejected, since "keep no backups at all" is a
    /// legitimate (if unusual) intent best expressed as `1` meaning "one
    /// backup," not as an error — a literal zero-backup mode is not
    /// currently exposed, since nothing in `docs/02_ARCHITECTURE.md` §23
    /// asks for one and it would silently discard a full file's worth of
    /// history on every rotation.
    pub(crate) fn open(
        base_path: PathBuf,
        max_file_bytes: u64,
        max_files: usize,
    ) -> io::Result<Self> {
        let max_files = max_files.max(1);
        let current = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&base_path)?;
        let current_size = current.metadata()?.len();
        Ok(Self {
            base_path,
            max_file_bytes,
            max_files,
            current,
            current_size,
        })
    }

    /// Appends `record` to the active file, rotating first if it would push
    /// the active file over `max_file_bytes`. A single `record` larger than
    /// `max_file_bytes` is written anyway (rotation cannot make an
    /// oversized record fit; refusing to write it would silently lose data,
    /// which `docs/01_PRODUCT_BIBLE.md` RULE-003 forbids) — see
    /// [`Self::write_record`]'s tests for this exact edge case.
    pub(crate) fn write_record(&mut self, record: &[u8]) -> io::Result<()> {
        let would_be = self.current_size + record.len() as u64;
        if self.current_size > 0 && would_be > self.max_file_bytes {
            self.rotate()?;
        }
        self.current.write_all(record)?;
        self.current_size += record.len() as u64;
        Ok(())
    }

    /// Flushes the active file to the OS. Does not `fsync`: log durability
    /// across a crash is best-effort by design (logs are diagnostic, not
    /// the Command Log; nothing in `docs/02_ARCHITECTURE.md` §23 requires
    /// fsync-level durability for them).
    pub(crate) fn flush(&mut self) -> io::Result<()> {
        self.current.flush()
    }

    fn rotated_path(&self, generation: usize) -> PathBuf {
        let mut name = self.base_path.clone().into_os_string();
        name.push(format!(".{generation}"));
        PathBuf::from(name)
    }

    fn rotate(&mut self) -> io::Result<()> {
        // Shift existing generations up: N-1 -> N, ..., 1 -> 2. Walking from
        // the top down means each rename's destination is guaranteed clear
        // (nothing has moved into it yet this pass).
        for generation in (1..self.max_files).rev() {
            let from = self.rotated_path(generation);
            if from.exists() {
                let to = self.rotated_path(generation + 1);
                std::fs::rename(&from, &to)?;
            }
        }
        // In case `max_files` shrank since a previous run, prune anything
        // that would now be beyond the retained window.
        let mut overflow = self.max_files + 1;
        while self.rotated_path(overflow).exists() {
            std::fs::remove_file(self.rotated_path(overflow))?;
            overflow += 1;
        }

        std::fs::rename(&self.base_path, self.rotated_path(1))?;
        self.current = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.base_path)?;
        self.current_size = 0;
        Ok(())
    }
}

/// Renders `path` for a log record: relative to `workspace_root` when it is
/// inside it, or a fixed placeholder when it is not. Full filesystem paths
/// outside the workspace MUST NOT reach the log
/// (`docs/02_ARCHITECTURE.md` §23 Privacy).
#[must_use]
pub fn redact_path(path: &Path, workspace_root: &Path) -> String {
    match path.strip_prefix(workspace_root) {
        Ok(relative) if relative.as_os_str().is_empty() => ".".to_string(),
        Ok(relative) => relative.display().to_string(),
        Err(_) => "<path outside workspace>".to_string(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    fn generations_present(dir: &Path, stem: &str, up_to: usize) -> Vec<bool> {
        (0..=up_to)
            .map(|generation| {
                let path = if generation == 0 {
                    dir.join(stem)
                } else {
                    dir.join(format!("{stem}.{generation}"))
                };
                path.exists()
            })
            .collect()
    }

    #[test]
    fn writes_without_rotation_when_under_the_limit() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("app.log");
        let mut file = SizeRotatingFile::open(base.clone(), 1024, 3).unwrap();
        file.write_record(b"hello\n").unwrap();
        file.flush().unwrap();
        assert_eq!(std::fs::read_to_string(&base).unwrap(), "hello\n");
        assert!(!dir.path().join("app.log.1").exists());
    }

    #[test]
    fn rotates_once_the_size_limit_would_be_exceeded() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("app.log");
        let mut file = SizeRotatingFile::open(base.clone(), 10, 3).unwrap();
        file.write_record(b"01234567\n").unwrap(); // 9 bytes, under 10
        file.write_record(b"01234567\n").unwrap(); // would be 18 > 10 -> rotate first
        file.flush().unwrap();

        assert_eq!(std::fs::read_to_string(&base).unwrap(), "01234567\n");
        assert_eq!(
            std::fs::read_to_string(dir.path().join("app.log.1")).unwrap(),
            "01234567\n"
        );
    }

    #[test]
    fn an_oversized_single_record_is_still_written_rather_than_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("app.log");
        let mut file = SizeRotatingFile::open(base.clone(), 4, 3).unwrap();
        file.write_record(b"this record is longer than the limit\n")
            .unwrap();
        file.flush().unwrap();
        assert_eq!(
            std::fs::read_to_string(&base).unwrap(),
            "this record is longer than the limit\n"
        );
    }

    #[test]
    fn retains_at_most_max_files_backup_generations() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("app.log");
        let mut file = SizeRotatingFile::open(base, 5, 2).unwrap();
        for i in 0..10u8 {
            file.write_record(format!("{i:04}\n").as_bytes()).unwrap();
        }
        file.flush().unwrap();

        // max_files = 2 means: active file + ".1" + ".2" (2 backups); ".3"
        // must never exist.
        let present = generations_present(dir.path(), "app.log", 3);
        assert!(present[0], "active file must exist");
        assert!(present[1], ".1 must exist after multiple rotations");
        assert!(present[2], ".2 must exist: max_files=2 retains two backups");
        assert!(!present[3], ".3 must not exist when max_files = 2");
    }

    #[test]
    fn reopening_an_existing_file_preserves_its_size_accounting() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("app.log");
        {
            let mut file = SizeRotatingFile::open(base.clone(), 100, 3).unwrap();
            file.write_record(b"0123456789\n").unwrap(); // 11 bytes
            file.flush().unwrap();
        }
        // Reopen: current_size must reflect the 11 bytes already on disk, so
        // a further write that would cross 100 bytes still rotates correctly
        // rather than resetting size accounting to 0 and over-filling.
        let mut file = SizeRotatingFile::open(base.clone(), 100, 3).unwrap();
        file.write_record(&[b'x'; 95]).unwrap(); // 11 + 95 = 106 > 100 -> rotate
        file.flush().unwrap();

        assert_eq!(std::fs::read_to_string(&base).unwrap().len(), 95);
        assert_eq!(
            std::fs::read_to_string(dir.path().join("app.log.1")).unwrap(),
            "0123456789\n"
        );
    }

    #[test]
    fn max_files_of_zero_is_normalized_to_one_not_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let base = dir.path().join("app.log");
        let mut file = SizeRotatingFile::open(base, 5, 0).unwrap();
        file.write_record(b"aaaaaa").unwrap();
        file.write_record(b"bbbbbb").unwrap();
        file.flush().unwrap();
        // Never panics, never errors; a single rotated generation exists.
        assert!(dir.path().join("app.log.1").exists());
    }

    #[test]
    fn redact_path_shows_relative_path_inside_the_workspace() {
        let root = Path::new("/home/user/workspace");
        let path = Path::new("/home/user/workspace/project/data.bin");
        assert_eq!(redact_path(path, root), "project/data.bin");
    }

    #[test]
    fn redact_path_hides_paths_outside_the_workspace() {
        let root = Path::new("/home/user/workspace");
        let path = Path::new("/etc/shadow");
        assert_eq!(redact_path(path, root), "<path outside workspace>");
    }

    #[test]
    fn redact_path_handles_the_workspace_root_itself() {
        let root = Path::new("/home/user/workspace");
        assert_eq!(redact_path(root, root), ".");
    }
}
