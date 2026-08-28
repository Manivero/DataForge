//! Byte ranges and read results.

use std::sync::Arc;

/// A half-open byte range `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteRange {
    /// Inclusive start offset.
    pub start: u64,
    /// Exclusive end offset.
    pub end: u64,
}

impl ByteRange {
    /// The range covering an entire blob of the given length.
    #[must_use]
    pub const fn full(len: u64) -> Self {
        Self { start: 0, end: len }
    }

    /// The number of bytes this range covers. Returns `0` rather than
    /// panicking if `end < start` (CORE-LAW-017: no panics on hostile input).
    #[must_use]
    pub const fn len(&self) -> u64 {
        if self.end > self.start {
            self.end - self.start
        } else {
            0
        }
    }

    /// Whether this range covers zero bytes.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// The result of a [`crate::ContentStore::read`] — a view over bytes that
/// may be an owned buffer or a slice of a memory-mapped file.
///
/// Per GOAL-008, a caller asking for a small range out of a huge blob must
/// not pay the cost of loading the whole blob —
/// [`LocalContentStore`](crate::LocalContentStore) always returns
/// [`ByteView::Mapped`].
#[derive(Clone)]
pub enum ByteView {
    /// An owned, heap-allocated buffer.
    Owned(Vec<u8>),
    /// A slice `[start, end)` of a memory-mapped file, read-only
    /// (CORE-INVARIANT-020).
    Mapped {
        /// The mapping. `Arc`-shared so cloning a `ByteView` is O(1).
        mmap: Arc<memmap2::Mmap>,
        /// Start offset into `mmap`.
        start: usize,
        /// End offset into `mmap` (exclusive).
        end: usize,
    },
}

impl ByteView {
    /// Borrows the underlying bytes.
    #[must_use]
    pub fn as_slice(&self) -> &[u8] {
        match self {
            Self::Owned(v) => v.as_slice(),
            Self::Mapped { mmap, start, end } => &mmap[*start..*end],
        }
    }

    /// The number of bytes in this view.
    #[must_use]
    pub fn len(&self) -> usize {
        self.as_slice().len()
    }

    /// Whether this view covers zero bytes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl std::fmt::Debug for ByteView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ByteView")
            .field("len", &self.len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_range_len_never_panics_on_inverted_range() {
        let r = ByteRange { start: 10, end: 5 };
        assert_eq!(r.len(), 0);
        assert!(r.is_empty());
    }

    #[test]
    fn byte_range_full_covers_zero_to_len() {
        let r = ByteRange::full(42);
        assert_eq!(r.start, 0);
        assert_eq!(r.end, 42);
        assert_eq!(r.len(), 42);
    }

    #[test]
    fn owned_view_exposes_its_bytes() {
        let v = ByteView::Owned(vec![1, 2, 3]);
        assert_eq!(v.as_slice(), &[1, 2, 3]);
        assert_eq!(v.len(), 3);
        assert!(!v.is_empty());
    }
}
