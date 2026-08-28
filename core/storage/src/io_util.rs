//! Small helpers shared by [`crate::content_store`] and
//! [`crate::document_store`].

use std::path::Path;

use dataforge_data_model::error::StorageError;
use dataforge_data_model::CoreError;

/// Builds a redacted [`CoreError::Storage`] from an I/O failure. Never
/// embeds the raw OS error's own text (which may contain a full path) —
/// only the caller-supplied `context` label — per `docs/14_SECURITY.md`
/// SEC-LAW-024.
pub(crate) fn io_err(context: &str, source: &(dyn std::error::Error + 'static)) -> CoreError {
    let _ = source;
    StorageError::Io {
        reason: context.to_string(),
    }
    .into()
}

/// Best-effort `fsync` of a directory, so a preceding `rename` into it is
/// durable across a crash, not just visible (`docs/08_PLATFORM_GOVERNANCE.md`
/// §4.1). See `TECH_DEBT.md` TECH-DEBT-005 — implemented for Unix, and
/// deliberately non-fatal if it fails, since the preceding `rename` (the
/// primary durability step) has already happened.
pub(crate) async fn fsync_dir_best_effort(dir: &Path) {
    if let Ok(file) = tokio::fs::File::open(dir).await {
        let _ = file.sync_all().await;
    }
}
