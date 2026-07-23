//! The canonical `DataType` system.
//!
//! Normatively specified in `docs/06_OPERATION_ENGINE.md` §8, but owned by
//! this crate (Core Layer) rather than by an Operation Engine crate — see
//! `DECISION_LOG.md` DECISION-004 for why. `docs/07_WORKFLOW_ENGINE.md` §5.4
//! `can_connect` is required to reuse the exact same compatibility rule as
//! `docs/06_OPERATION_ENGINE.md` §8.2 `is_compatible`; having one
//! implementation here, that both future crates depend on, satisfies that
//! reuse requirement by construction rather than by convention.

use dataforge_common::CapabilityId;

/// A `DataType::Custom` identifier — an alias for [`CapabilityId`], per
/// `docs/06_OPERATION_ENGINE.md` §3.5 ("That same Capability ID rule
/// extends to `DataType::Custom` identifiers registered by Plugin").
pub type CustomTypeId = CapabilityId;

/// The top-level classification of a `DataSlice`'s content.
///
/// Mirrors the enum literally given in `docs/06_OPERATION_ENGINE.md` §8.1.
/// A handful of nested payload types (`TextEncoding`, `CsvDialect`,
/// `ImageFormat`, `AudioFormat`, `TableSchema`) are not exhaustively
/// specified anywhere in the source documents; the definitions below are a
/// deliberately minimal, documented best effort, not an invented expansion
/// of scope — each is called out below.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum DataType {
    /// Raw, untyped bytes. Universally compatible in both directions — see
    /// [`DataType::is_compatible`].
    Binary,
    /// Text with a specific encoding.
    Text(TextEncoding),
    /// JSON.
    Json,
    /// XML.
    Xml,
    /// YAML.
    Yaml,
    /// TOML.
    Toml,
    /// CSV with a specific dialect.
    Csv(CsvDialect),
    /// A string already known to be hex-encoded bytes.
    HexString,
    /// A string already known to be Base64-encoded bytes.
    Base64,
    /// PEM-encoded data.
    Pem,
    /// An image in a specific format.
    Image(ImageFormat),
    /// Audio in a specific format.
    Audio(AudioFormat),
    /// A packet capture.
    Pcap,
    /// A parsed HTTP request.
    HttpRequest,
    /// A parsed HTTP response.
    HttpResponse,
    /// A Plugin-registered type, identified by [`CustomTypeId`].
    Custom(CustomTypeId),
    /// Tabular data with a known column schema.
    Table(TableSchema),
    /// Generic hierarchical/tree-shaped data.
    Tree,
    /// Matches, and is matched by, everything — see
    /// [`DataType::is_compatible`].
    Any,
}

impl DataType {
    /// Whether a value of type `self` may flow into a port declared as
    /// `target`, without an explicit converting Operation in between.
    ///
    /// This is the single implementation backing both
    /// `docs/06_OPERATION_ENGINE.md` §8.2 (`is_compatible`, Operation
    /// input/output checking) and `docs/07_WORKFLOW_ENGINE.md` §5.4
    /// (`can_connect`, Edge type checking) — see module docs.
    ///
    /// Implicit conversions are allowed only where they are guaranteed not
    /// to lose information (`docs/06_OPERATION_ENGINE.md` §8.3): identical
    /// types, anything into/out of [`DataType::Any`], anything into/out of
    /// [`DataType::Binary`], and any two [`DataType::Text`] regardless of
    /// encoding. Everything else — including two [`DataType::Csv`] values
    /// with *different* dialects — requires an explicit converting
    /// Operation, because payload-bearing variants are compared
    /// structurally (`self == target`), not just by variant.
    #[must_use]
    pub fn is_compatible(&self, target: &DataType) -> bool {
        match (self, target) {
            (a, b) if a == b => true,
            (_, DataType::Any) => true,
            (DataType::Any, _) => true,
            (DataType::Binary, _) => true,
            (_, DataType::Binary) => true,
            (DataType::Text(_), DataType::Text(_)) => true,
            _ => false,
        }
    }
}

/// A text encoding.
///
/// Not exhaustively enumerated in the source documents (mentioned only via
/// the "Unicode (UTF-8/16/32)" Operation category in
/// `docs/06_OPERATION_ENGINE.md` §7.1); this is a minimal, documented best
/// effort covering the encodings that category implies, plus an
/// [`TextEncoding::Other`] escape hatch rather than a closed guess.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum TextEncoding {
    /// UTF-8.
    Utf8,
    /// UTF-16, little-endian.
    Utf16Le,
    /// UTF-16, big-endian.
    Utf16Be,
    /// UTF-32, little-endian.
    Utf32Le,
    /// UTF-32, big-endian.
    Utf32Be,
    /// 7-bit ASCII.
    Ascii,
    /// ISO-8859-1 / Latin-1.
    Latin1,
    /// Any encoding not listed above, named explicitly (e.g. `"shift_jis"`).
    Other(String),
}

/// The dialect of a CSV `DataType::Csv` payload.
///
/// Not specified field-by-field anywhere in the source documents; this is a
/// minimal, documented best effort covering the parameters that make two
/// CSV documents structurally incompatible without conversion.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct CsvDialect {
    /// Field delimiter byte (default: `,`).
    pub delimiter: u8,
    /// Quote character byte (default: `"`).
    pub quote: u8,
    /// Whether the first row is a header row.
    pub has_header: bool,
}

impl Default for CsvDialect {
    fn default() -> Self {
        Self {
            delimiter: b',',
            quote: b'"',
            has_header: true,
        }
    }
}

/// An image format, per the Image Viewer's supported set
/// (`docs/11_VIEWER_SYSTEM.md` §6.1: "PNG, JPEG, GIF, WebP, BMP").
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum ImageFormat {
    /// PNG.
    Png,
    /// JPEG.
    Jpeg,
    /// GIF.
    Gif,
    /// WebP.
    WebP,
    /// BMP.
    Bmp,
    /// Any format not listed above, named explicitly.
    Other(String),
}

/// An audio format, per the Audio Spectrogram Viewer's mentioned set
/// (`docs/11_VIEWER_SYSTEM.md` §6.2: "WAV, MP3").
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[non_exhaustive]
pub enum AudioFormat {
    /// WAV.
    Wav,
    /// MP3.
    Mp3,
    /// FLAC.
    Flac,
    /// Ogg/Vorbis.
    Ogg,
    /// Any format not listed above, named explicitly.
    Other(String),
}

/// A single column of a [`TableSchema`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct ColumnDescriptor {
    /// Column name.
    pub name: String,
    /// The column's own `DataType` (recursive: a column may itself be
    /// `Table`, `Json`, etc.).
    pub data_type: DataType,
}

/// The schema of a `DataType::Table` payload.
///
/// Not specified anywhere in the source documents beyond the bare
/// `Table(TableSchema)` variant name in `docs/06_OPERATION_ENGINE.md` §8.1;
/// this is a minimal, documented best effort.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct TableSchema {
    /// Ordered column definitions.
    pub columns: Vec<ColumnDescriptor>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_types_are_compatible() {
        assert!(DataType::Json.is_compatible(&DataType::Json));
        assert!(DataType::Csv(CsvDialect::default())
            .is_compatible(&DataType::Csv(CsvDialect::default())));
    }

    #[test]
    fn any_is_universally_compatible_both_directions() {
        assert!(DataType::Json.is_compatible(&DataType::Any));
        assert!(DataType::Any.is_compatible(&DataType::Json));
        assert!(DataType::Any.is_compatible(&DataType::Any));
    }

    #[test]
    fn binary_is_universally_compatible_both_directions() {
        assert!(DataType::Json.is_compatible(&DataType::Binary));
        assert!(DataType::Binary.is_compatible(&DataType::Json));
    }

    #[test]
    fn text_is_compatible_regardless_of_encoding() {
        assert!(
            DataType::Text(TextEncoding::Utf8).is_compatible(&DataType::Text(TextEncoding::Ascii))
        );
        assert!(DataType::Text(TextEncoding::Latin1)
            .is_compatible(&DataType::Text(TextEncoding::Utf16Le)));
    }

    #[test]
    fn unrelated_types_are_not_compatible() {
        assert!(!DataType::Json.is_compatible(&DataType::Xml));
        assert!(!DataType::Pcap.is_compatible(&DataType::HttpRequest));
    }

    #[test]
    fn csv_with_different_dialects_is_not_compatible_without_conversion() {
        let comma = DataType::Csv(CsvDialect::default());
        let semicolon = DataType::Csv(CsvDialect {
            delimiter: b';',
            ..CsvDialect::default()
        });
        assert!(
            !comma.is_compatible(&semicolon),
            "different CSV dialects must require an explicit converting Operation"
        );
    }

    #[test]
    fn custom_type_compatibility_is_by_capability_id() {
        use uuid::Uuid;
        let ns = Uuid::NAMESPACE_URL;
        let a = DataType::Custom(CustomTypeId::from_reverse_domain(ns, "com.example.type-a"));
        let a_again = DataType::Custom(CustomTypeId::from_reverse_domain(ns, "com.example.type-a"));
        let b = DataType::Custom(CustomTypeId::from_reverse_domain(ns, "com.example.type-b"));
        assert!(a.is_compatible(&a_again));
        assert!(!a.is_compatible(&b));
    }

    #[test]
    fn table_schema_recursion_compiles_and_compares_structurally() {
        let build = || {
            DataType::Table(TableSchema {
                columns: vec![ColumnDescriptor {
                    name: "id".into(),
                    data_type: DataType::Text(TextEncoding::Utf8),
                }],
            })
        };
        let a = build();
        let b = build();
        assert!(
            a.is_compatible(&b),
            "independently-built, structurally-identical Table types must be compatible"
        );
    }

    proptest::proptest! {
        #[test]
        fn is_compatible_is_reflexive_for_any_text_encoding(enc in "[a-z]{1,8}") {
            let t = DataType::Text(TextEncoding::Other(enc));
            proptest::prop_assert!(t.is_compatible(&t.clone()));
        }
    }
}
