//! Core Layer entity identifiers and the `DataSlice` metadata envelope.
//!
//! `docs/05_CORE_ENGINE.md` §2.1 describes `DataSlice` as consisting of an
//! id, a `content_digest`, a byte length, a `DataType`, encoding/MIME
//! metadata, a source/provenance reference, and an optional
//! `DerivationRecord`. The actual byte *payload* (`Owned`/`Borrowed`/
//! `Mapped`/`Stream`, per `docs/06_OPERATION_ENGINE.md` §3.4) requires
//! `core/storage`'s mmap/streaming machinery (Milestone 3) and deliberately
//! does not live here — this module owns the schema/metadata half only:
//! [`DataSliceMetadata`]. Combining metadata with a live byte handle is
//! `core/storage`'s job.

use dataforge_common::ContentDigest;

use crate::data_type::DataType;

dataforge_common::define_instance_id!(
    /// Identifies a `DataSlice` (`docs/05_CORE_ENGINE.md` §2.1).
    DataSliceId
);

dataforge_common::define_instance_id!(
    /// Identifies a `Document` (`docs/05_CORE_ENGINE.md` §2.3).
    DocumentId
);

dataforge_common::define_instance_id!(
    /// Identifies a `Snapshot` (`docs/05_CORE_ENGINE.md` §2.3).
    SnapshotId
);

/// Where a `DataSlice`'s bytes originally came from.
///
/// Deliberately minimal for this milestone: enough to distinguish "typed in
/// / pasted", "read from an external file by digest", and "produced by a
/// prior Operation" without yet modeling the full provenance DAG (that
/// requires `OperationId`, not implemented until Milestone 7 — see
/// `TECH_DEBT.md` TECH-DEBT-002).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ProvenanceSource {
    /// Entered directly by the user (paste, typed value) with no external
    /// file reference.
    UserInput,
    /// Read from an external file, referenced by digest
    /// (`docs/08_PLATFORM_GOVERNANCE.md` §3.1 `reference` portability
    /// class). The path itself is intentionally not carried here — paths
    /// are redacted/relative concerns owned by the Project System
    /// (`docs/12_PROJECT_SYSTEM.md` PRJ-LAW-026).
    ExternalFile {
        /// Digest of the referenced file's content at the time of
        /// ingestion.
        digest: ContentDigest,
    },
    /// Produced by an Operation. The full `DerivationRecord` this implies
    /// is not yet modeled — see `TECH_DEBT.md` TECH-DEBT-002. This variant
    /// exists so callers can at least distinguish "derived" from "original"
    /// today, ahead of the Operation Engine landing.
    Derived,
}

/// The descriptive envelope of a `DataSlice`: identity, type, and
/// provenance — everything *except* the live byte payload.
///
/// Per CORE-LAW-018 / CORE-INVARIANT-013, once committed this is never
/// mutated in place; a change produces a new `DataSliceMetadata` with a new
/// [`DataSliceId`] and a new [`ContentDigest`], not an edit to this one.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DataSliceMetadata {
    id: DataSliceId,
    content_digest: ContentDigest,
    byte_length: u64,
    data_type: DataType,
    encoding: Option<String>,
    mime_type: Option<String>,
    source: ProvenanceSource,
}

impl DataSliceMetadata {
    /// Constructs a new, freshly-identified `DataSliceMetadata`.
    ///
    /// This only builds the *metadata*; it does not verify that
    /// `content_digest`/`byte_length` actually match a real byte buffer —
    /// that pairing is `core/storage`'s responsibility once it exists
    /// (`ContentStore::commit`, `docs/05_CORE_ENGINE.md` §3).
    #[must_use]
    pub fn new(
        content_digest: ContentDigest,
        byte_length: u64,
        data_type: DataType,
        source: ProvenanceSource,
    ) -> Self {
        Self {
            id: DataSliceId::new(),
            content_digest,
            byte_length,
            data_type,
            encoding: None,
            mime_type: None,
            source,
        }
    }

    /// Sets the encoding metadata (builder-style).
    #[must_use]
    pub fn with_encoding(mut self, encoding: impl Into<String>) -> Self {
        self.encoding = Some(encoding.into());
        self
    }

    /// Sets the MIME type metadata (builder-style).
    #[must_use]
    pub fn with_mime_type(mut self, mime_type: impl Into<String>) -> Self {
        self.mime_type = Some(mime_type.into());
        self
    }

    /// This slice's identity.
    #[must_use]
    pub const fn id(&self) -> DataSliceId {
        self.id
    }

    /// The content digest of the exact canonical bytes this metadata
    /// describes.
    #[must_use]
    pub const fn content_digest(&self) -> ContentDigest {
        self.content_digest
    }

    /// Byte length. Per `docs/08_PLATFORM_GOVERNANCE.md` §2.1, content
    /// equality is `content_digest` **and** length together — callers
    /// comparing two slices for identity must compare both fields, not the
    /// digest alone.
    #[must_use]
    pub const fn byte_length(&self) -> u64 {
        self.byte_length
    }

    /// This slice's `DataType`.
    #[must_use]
    pub const fn data_type(&self) -> &DataType {
        &self.data_type
    }

    /// Encoding metadata, if set.
    #[must_use]
    pub fn encoding(&self) -> Option<&str> {
        self.encoding.as_deref()
    }

    /// MIME type metadata, if set.
    #[must_use]
    pub fn mime_type(&self) -> Option<&str> {
        self.mime_type.as_deref()
    }

    /// Where this slice's bytes came from.
    #[must_use]
    pub const fn source(&self) -> &ProvenanceSource {
        &self.source
    }

    /// Two `DataSliceMetadata` values describe identical content iff both
    /// their digest and their length match
    /// (`docs/08_PLATFORM_GOVERNANCE.md` §2.1: "Равенство содержимого
    /// определяется content_digest и length; instance ID не является хешем
    /// и не используется для доказательства целостности").
    #[must_use]
    pub fn has_same_content_as(&self, other: &Self) -> bool {
        self.content_digest == other.content_digest && self.byte_length == other.byte_length
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data_type::TextEncoding;

    fn sample(bytes: &[u8]) -> DataSliceMetadata {
        DataSliceMetadata::new(
            ContentDigest::of(bytes),
            bytes.len() as u64,
            DataType::Text(TextEncoding::Utf8),
            ProvenanceSource::UserInput,
        )
    }

    #[test]
    fn two_slices_from_identical_bytes_have_same_content_but_different_identity() {
        let a = sample(b"hello");
        let b = sample(b"hello");
        assert_ne!(
            a.id(),
            b.id(),
            "instance id is not a content hash (08_PLATFORM_GOVERNANCE.md §2.1)"
        );
        assert!(a.has_same_content_as(&b));
    }

    #[test]
    fn different_bytes_are_different_content() {
        let a = sample(b"hello");
        let b = sample(b"world");
        assert!(!a.has_same_content_as(&b));
    }

    #[test]
    fn instance_id_type_is_not_interchangeable_with_a_different_entity_kind() {
        // This is a compile-time property, not a runtime assertion: the
        // following would not compile if uncommented, which is the point.
        // let _: DocumentId = DataSliceId::new(); // <- type error by design
        let slice_id = DataSliceId::new();
        let doc_id = DocumentId::new();
        assert_ne!(slice_id.to_string(), String::new());
        assert_ne!(doc_id.to_string(), String::new());
    }

    #[test]
    fn every_generated_id_type_round_trips_through_instance_id() {
        // Exercises from_instance_id/as_instance_id/Display/Default for each
        // of the three macro invocations in this module.
        let slice_id = DataSliceId::new();
        let raw = slice_id.as_instance_id();
        assert_eq!(DataSliceId::from_instance_id(raw), slice_id);
        assert_ne!(DataSliceId::default(), DataSliceId::default());

        let doc_id = DocumentId::new();
        let raw = doc_id.as_instance_id();
        assert_eq!(DocumentId::from_instance_id(raw), doc_id);
        assert_ne!(DocumentId::default(), DocumentId::default());

        let snap_id = SnapshotId::new();
        let raw = snap_id.as_instance_id();
        assert_eq!(SnapshotId::from_instance_id(raw), snap_id);
        assert_ne!(SnapshotId::default(), SnapshotId::default());
        assert_eq!(snap_id.to_string(), raw.to_string());
    }

    #[test]
    fn builder_methods_set_optional_metadata() {
        let m = sample(b"data")
            .with_encoding("utf-8")
            .with_mime_type("text/plain");
        assert_eq!(m.encoding(), Some("utf-8"));
        assert_eq!(m.mime_type(), Some("text/plain"));
    }
}
