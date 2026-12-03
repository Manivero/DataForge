//! The integrity report produced when a Project is opened.
//!
//! `docs/12_PROJECT_SYSTEM.md` PRJ-LAW-045: a Project whose Documents do not
//! match what its Snapshot claims must not open in a contradictory state —
//! it opens **read-only with an explanation** (UX-005: what happened, why,
//! what to do). The report is returned as data rather than logged, keeping
//! this crate free of any Infrastructure dependency (PRINCIPLE-008) and
//! letting the UI present it.
//!
//! Every message here is within the redacted set (`docs/14_SECURITY.md`
//! SEC-LAW-024): ids, entity keys and structural reasons only — never
//! payload content or filesystem paths.

use std::fmt;

use dataforge_data_model::DocumentId;

use crate::entity::EntityKey;

/// One problem found while verifying a Project's Snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum IntegrityIssue {
    /// The Snapshot references a Document that does not exist.
    DocumentMissing {
        /// The missing Document.
        document_id: DocumentId,
    },
    /// The Document exists but failed its digest/format check.
    DocumentCorrupt {
        /// The corrupt Document.
        document_id: DocumentId,
        /// Redacted description of what failed.
        reason: String,
    },
    /// The Document is intact but is not a valid Project entity (wrong
    /// envelope shape, invalid key, or a misused reserved kind).
    DocumentMalformed {
        /// The malformed Document.
        document_id: DocumentId,
        /// Redacted description of what was wrong.
        reason: String,
    },
    /// More than one Document in the Snapshot claims the same entity.
    /// The entity is ambiguous, so it is withheld from the index.
    DuplicateEntity {
        /// The contested entity.
        key: EntityKey,
        /// Every Document claiming it.
        document_ids: Vec<DocumentId>,
    },
}

impl fmt::Display for IntegrityIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DocumentMissing { document_id } => {
                write!(
                    f,
                    "document {document_id} is referenced by the snapshot but missing"
                )
            }
            Self::DocumentCorrupt {
                document_id,
                reason,
            } => write!(f, "document {document_id} is corrupt: {reason}"),
            Self::DocumentMalformed {
                document_id,
                reason,
            } => write!(
                f,
                "document {document_id} is not a valid project entity: {reason}"
            ),
            Self::DuplicateEntity { key, document_ids } => write!(
                f,
                "entity {key} is claimed by {} documents; it is ambiguous",
                document_ids.len()
            ),
        }
    }
}

/// Everything wrong with a Project at open time. Empty means clean.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct IntegrityReport {
    /// The issues found, in the order discovered.
    pub issues: Vec<IntegrityIssue>,
}

impl IntegrityReport {
    /// `true` if nothing was wrong.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.issues.is_empty()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn default_report_is_clean_and_issues_make_it_dirty() {
        let mut report = IntegrityReport::default();
        assert!(report.is_clean());
        report.issues.push(IntegrityIssue::DocumentMissing {
            document_id: DocumentId::new(),
        });
        assert!(!report.is_clean());
    }

    #[test]
    fn issue_messages_name_ids_and_keys_but_nothing_else() {
        let id = DocumentId::new();
        let key = EntityKey::new("workflow", "w1").unwrap();
        let msgs = [
            IntegrityIssue::DocumentMissing { document_id: id }.to_string(),
            IntegrityIssue::DocumentCorrupt {
                document_id: id,
                reason: "digest mismatch".into(),
            }
            .to_string(),
            IntegrityIssue::DuplicateEntity {
                key,
                document_ids: vec![id, DocumentId::new()],
            }
            .to_string(),
        ];
        assert!(msgs[0].contains(&id.to_string()));
        assert!(msgs[1].contains("digest mismatch"));
        assert!(msgs[2].contains("workflow/w1") && msgs[2].contains("2 documents"));
    }
}
