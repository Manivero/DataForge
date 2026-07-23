//! Content-addressed digests.

use std::fmt;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

const HEX_DIGITS: &[u8; 16] = b"0123456789abcdef";

/// A BLAKE3 content digest over exact canonical bytes.
///
/// Per `docs/05_CORE_ENGINE.md` §2.1 and `docs/08_PLATFORM_GOVERNANCE.md`
/// §2.1: content equality of a `DataSlice` is defined by its
/// `content_digest` **and** its byte length together. This type carries only
/// the digest — a caller that needs a length-independent identity proof
/// (i.e. the actual equality rule) must carry the length alongside it; that
/// is intentionally not bundled in here so this type stays a pure digest,
/// reusable anywhere a BLAKE3 hash is needed (not just for `DataSlice`).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContentDigest([u8; 32]);

impl ContentDigest {
    /// Computes the BLAKE3 digest of `bytes`.
    #[must_use]
    pub fn of(bytes: &[u8]) -> Self {
        Self(*blake3::hash(bytes).as_bytes())
    }

    /// Returns the raw 32-byte digest.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Renders the digest as 64 lowercase hex characters.
    #[must_use]
    pub fn to_hex(&self) -> String {
        let mut s = String::with_capacity(64);
        for byte in self.0 {
            s.push(HEX_DIGITS[(byte >> 4) as usize] as char);
            s.push(HEX_DIGITS[(byte & 0x0f) as usize] as char);
        }
        s
    }

    /// Parses a digest from exactly 64 hex characters (case-insensitive).
    ///
    /// Returns `None` rather than panicking: this parses untrusted input
    /// (`docs/08_PLATFORM_GOVERNANCE.md` §5.1) and MUST fail closed on
    /// malformed data instead of crashing (`docs/05_CORE_ENGINE.md`
    /// CORE-LAW-017).
    #[must_use]
    pub fn from_hex(s: &str) -> Option<Self> {
        if s.len() != 64 || !s.is_ascii() {
            return None;
        }
        let bytes = s.as_bytes();
        let mut out = [0u8; 32];
        for (i, out_byte) in out.iter_mut().enumerate() {
            let hi = hex_val(bytes[i * 2])?;
            let lo = hex_val(bytes[i * 2 + 1])?;
            *out_byte = (hi << 4) | lo;
        }
        Some(Self(out))
    }
}

const fn hex_val(c: u8) -> Option<u8> {
    match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    }
}

impl fmt::Debug for ContentDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ContentDigest")
            .field(&self.to_hex())
            .finish()
    }
}

impl fmt::Display for ContentDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

// Serialized as a plain hex string (e.g. inside a Snapshot filename
// `snap-<digest>`, `docs/12_PROJECT_SYSTEM.md` §3.2), not as a 32-element
// JSON array of numbers.
impl Serialize for ContentDigest {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for ContentDigest {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::from_hex(&s).ok_or_else(|| {
            serde::de::Error::custom("expected 64 hex characters for a BLAKE3 ContentDigest")
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn same_input_yields_same_digest() {
        assert_eq!(ContentDigest::of(b"hello"), ContentDigest::of(b"hello"));
    }

    #[test]
    fn different_input_yields_different_digest() {
        assert_ne!(ContentDigest::of(b"hello"), ContentDigest::of(b"hellp"));
    }

    #[test]
    fn matches_the_blake3_crate_directly() {
        let bytes = b"DataForge";
        let via_wrapper = ContentDigest::of(bytes);
        let via_crate = blake3::hash(bytes);
        assert_eq!(via_wrapper.as_bytes(), via_crate.as_bytes());
    }

    #[test]
    fn hex_round_trips() {
        let d = ContentDigest::of(b"round trip me");
        let hex = d.to_hex();
        assert_eq!(hex.len(), 64);
        assert_eq!(ContentDigest::from_hex(&hex), Some(d));
    }

    #[test]
    fn from_hex_rejects_malformed_input_instead_of_panicking() {
        assert_eq!(ContentDigest::from_hex(""), None);
        assert_eq!(ContentDigest::from_hex("not-hex-and-wrong-length"), None);
        assert_eq!(ContentDigest::from_hex(&"zz".repeat(32)), None); // right length, invalid chars
        assert_eq!(ContentDigest::from_hex(&"ab".repeat(31)), None); // one byte short
    }

    #[test]
    fn from_hex_accepts_uppercase() {
        let d = ContentDigest::of(b"case insensitivity");
        let upper = d.to_hex().to_uppercase();
        assert_eq!(ContentDigest::from_hex(&upper), Some(d));
    }

    #[test]
    fn serializes_as_a_plain_hex_json_string_not_a_byte_array() {
        let d = ContentDigest::of(b"serde shape");
        let json = serde_json::to_string(&d).expect("invariant: serializing a digest never fails");
        assert_eq!(json, format!("\"{}\"", d.to_hex()));
    }

    #[test]
    fn serde_round_trips() {
        let d = ContentDigest::of(b"serde round trip");
        let json = serde_json::to_string(&d).expect("invariant: serializing a digest never fails");
        let back: ContentDigest = serde_json::from_str(&json)
            .expect("invariant: round-tripping our own output never fails");
        assert_eq!(d, back);
    }
}
