//! Session sections: independently checkpointed pieces of interface state.
//!
//! The Workspace State Document of `docs/12_PROJECT_SYSTEM.md` §4.4 carries
//! windows, layout presets, tabs, scroll positions, selection, and so on.
//! Those types belong to the UI/Application layers, which do not exist yet —
//! and `PRJ-LAW-018` requires such transient interface state to stay out of
//! domain Snapshots. So this crate provides the *mechanism* (named, sealed,
//! atomically written sections) and leaves the content opaque, owned and
//! versioned by whoever writes it (`"layout"`, `"tabs"`, `"viewers"`, …).
//!
//! One file per section makes a checkpoint *incremental*: only the sections
//! that changed are rewritten, never the whole state (PRJ-LAW-038,
//! PRJ-ANTI-040). A damaged section loses only itself.

use std::fmt;

use dataforge_common::UtcTimestamp;
use dataforge_data_model::error::ValidationError;
use dataforge_data_model::CoreError;
use serde::{Deserialize, Serialize};

use crate::manifest::SessionId;

/// Longest accepted section name, in bytes.
pub const MAX_SECTION_NAME_LEN: usize = 64;

/// Validates a section name. It becomes a file name, so it is restricted to
/// a conservative, portable charset: 1–[`MAX_SECTION_NAME_LEN`] bytes, an
/// ASCII letter or digit first, then ASCII letters, digits, `.`, `_` or `-`.
pub(crate) fn validate_section_name(name: &str) -> Result<(), CoreError> {
    let mut chars = name.chars();
    let valid = chars.next().is_some_and(|c| c.is_ascii_alphanumeric())
        && name.len() <= MAX_SECTION_NAME_LEN
        && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));
    if valid {
        Ok(())
    } else {
        Err(ValidationError::new(format!(
            "section name must be 1-{MAX_SECTION_NAME_LEN} ASCII letters, digits, '.', '_' or '-', starting with a letter or digit"
        ))
        .into())
    }
}

/// A checkpointed section, as restored or as last written.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct SectionRecord {
    /// The writer's own schema version for `value`.
    pub schema_version: u32,
    /// When it was checkpointed.
    pub saved_at: UtcTimestamp,
    /// The session that checkpointed it. A value differing from the current
    /// session's id is state restored from an earlier session.
    pub session_id: SessionId,
    /// The writer-defined content. Opaque to the Workspace service.
    pub value: serde_json::Value,
}

/// What is stored inside a section's sealed envelope. (The writer's schema
/// version rides in the envelope itself.)
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SectionPayload {
    pub(crate) session_id: SessionId,
    pub(crate) saved_at: UtcTimestamp,
    pub(crate) value: serde_json::Value,
}

/// A problem found while restoring the previous session's sections. The
/// Workspace still opens — losing interface state is never worth refusing to
/// open a Workspace — but the user can be told what was lost.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RestoreIssue {
    /// A section file failed its integrity check or is not a valid section.
    /// It is withheld; the next checkpoint of that section replaces it.
    SectionCorrupt {
        /// The affected section.
        section: String,
        /// Redacted description of what failed.
        reason: String,
    },
    /// A section file exists but could not be read (permissions, I/O error).
    /// It is withheld; unlike corruption, the file may be perfectly intact —
    /// the next checkpoint of that section will replace it regardless.
    SectionUnreadable {
        /// The affected section.
        section: String,
        /// Redacted description of what failed.
        reason: String,
    },
    /// The sessions directory itself could not be listed, so no saved state
    /// could be restored at all.
    SessionStateUnavailable {
        /// Redacted description of what failed.
        reason: String,
    },
}

impl fmt::Display for RestoreIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SectionCorrupt { section, reason } => {
                write!(f, "saved state '{section}' could not be restored: {reason}")
            }
            Self::SectionUnreadable { section, reason } => {
                write!(f, "saved state '{section}' could not be read: {reason}")
            }
            Self::SessionStateUnavailable { reason } => {
                write!(f, "saved interface state is unavailable: {reason}")
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn section_names_are_file_safe() {
        let too_long = "a".repeat(MAX_SECTION_NAME_LEN + 1);
        let at_limit = "a".repeat(MAX_SECTION_NAME_LEN);
        for ok in [
            "layout",
            "tabs",
            "viewer.hex-1",
            "a",
            "A_b.c-d",
            at_limit.as_str(),
        ] {
            assert!(validate_section_name(ok).is_ok(), "{ok:?}");
        }
        for bad in [
            "",
            "-x",
            ".hidden",
            "_x",
            "a b",
            "a/b",
            "a\\b",
            "a:b",
            "x.json.tmp?",
            "üml",
            "nul\0",
            too_long.as_str(),
        ] {
            assert!(
                matches!(validate_section_name(bad), Err(CoreError::Validation(_))),
                "{bad:?} accepted"
            );
        }
    }

    #[test]
    fn restore_issue_message_names_the_section_and_reason() {
        let text = RestoreIssue::SectionCorrupt {
            section: "layout".into(),
            reason: "digest mismatch".into(),
        }
        .to_string();
        assert!(
            text.contains("layout") && text.contains("digest mismatch"),
            "{text}"
        );
    }
}
