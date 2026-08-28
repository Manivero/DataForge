//! The `DataSlice` metadata envelope.
//!
//! `docs/05_CORE_ENGINE.md` §2.1 describes `DataSlice` as consisting of an
//! id, a `content_digest`, a byte length, a `DataType`, encoding/MIME
//! metadata, a source/provenance reference, and an optional
//! `DerivationRecord`. The actual byte *payload* (`Owned`/`Borrowed`/
//! `Mapped`/`Stream`, per `docs/06_OPERATION_ENGINE.md` §3.4) requires
//! `core/storage`'s mmap/streaming machinery and deliberately does not live
//! here — this module owns the schema/metadata half only:
//! [`DataSliceMetadata`]. Combining metadata with a live byte handle is
//! `core/storage`'s job (see `dataforge_storage::ContentStore`).

use dataforge_common::ContentDigest;

use crate::data_type::DataType;
use crate::ids::DataSliceId;

/// Where a `DataSlice`'s bytes originally came from.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ProvenanceSource {
    /// Entered directly by the user (paste, typed value) with no external
    /// file reference.
    UserInput,
    /// Read from an external file, referenced by digest
    /// (`docs/08_PLATFORM_GOVERNANCE.md` §3.1 `reference` portability
    /// class).
    ExternalFile {
        /// Digest of the referenced file's content at the time of
        /// ingestion.
        digest: ContentDigest,
    },
    /// Produced by an Operation. The full `DerivationRecord` this implies
    /// is not yet modeled — see `TECH_DEBT.md` TECH-DEBT-002.
    Derived,
}

/// The descriptive envelope of a `DataSlice`: identity, type, and
/// provenance — everything *except* the live byte payload.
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

    /// Byte length.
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
    /// their digest and their length match.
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
        assert_ne!(a.id(), b.id());
        assert!(a.has_same_content_as(&b));
    }

    #[test]
    fn different_bytes_are_different_content() {
        let a = sample(b"hello");
        let b = sample(b"world");
        assert!(!a.has_same_content_as(&b));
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
