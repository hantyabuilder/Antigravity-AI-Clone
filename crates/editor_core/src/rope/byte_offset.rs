//! Module `editor_core::rope::byte_offset`.
//!
//! Domain responsibility: strong typed UTF-8 byte offset primitives, saturated
//! displacement math, UTF-8 char-boundary clamping, and span length helpers.

use core::fmt;
use core::ops::{Add, Sub};

use serde::{Deserialize, Serialize};

use crate::error::{EditorCoreError, Result};

/// Zero-based UTF-8 byte position inside a text buffer or rope chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct ByteOffset(pub usize);

impl ByteOffset {
    /// Origin byte offset at the start of a buffer.
    pub const ZERO: Self = Self(0);

    /// Wraps a raw byte index into a [`ByteOffset`].
    #[must_use]
    pub const fn new(bytes: usize) -> Self {
        Self(bytes)
    }

    /// Returns the raw byte count from buffer start.
    #[must_use]
    pub const fn as_usize(self) -> usize {
        self.0
    }

    /// Saturating addition of `delta` bytes.
    #[must_use]
    pub const fn saturating_add(self, delta: usize) -> Self {
        Self(self.0.saturating_add(delta))
    }

    /// Saturating subtraction of `delta` bytes.
    #[must_use]
    pub const fn saturating_sub(self, delta: usize) -> Self {
        Self(self.0.saturating_sub(delta))
    }

    /// Clamps this offset so it never exceeds `max_len`.
    #[must_use]
    pub const fn clamp_to_len(self, max_len: usize) -> Self {
        if self.0 > max_len {
            Self(max_len)
        } else {
            self
        }
    }

    /// Computes unsigned byte distance between two offsets.
    #[must_use]
    pub const fn abs_diff(self, other: Self) -> usize {
        self.0.abs_diff(other.0)
    }

    /// Snaps `self` down to the nearest valid UTF-8 character boundary within `text`.
    #[must_use]
    pub fn floor_char_boundary(self, text: &str) -> Self {
        let mut pos = self.0.min(text.len());
        while pos > 0 && !text.is_char_boundary(pos) {
            pos -= 1;
        }
        Self(pos)
    }

    /// Snaps `self` up to the nearest valid UTF-8 character boundary within `text`.
    #[must_use]
    pub fn ceil_char_boundary(self, text: &str) -> Self {
        let mut pos = self.0.min(text.len());
        while pos < text.len() && !text.is_char_boundary(pos) {
            pos += 1;
        }
        Self(pos)
    }

    /// Validates that `self` lies on a UTF-8 code-point boundary in `text`.
    pub fn ensure_char_boundary(self, text: &str) -> Result<Self> {
        if self.0 > text.len() {
            return Err(EditorCoreError::OutOfBounds {
                offset: self.0,
                length: text.len(),
            });
        }
        if !text.is_char_boundary(self.0) {
            return Err(EditorCoreError::InvalidUtf8Boundary(self.0));
        }
        Ok(self)
    }
}

impl From<usize> for ByteOffset {
    fn from(value: usize) -> Self {
        Self(value)
    }
}

impl From<ByteOffset> for usize {
    fn from(value: ByteOffset) -> Self {
        value.0
    }
}

impl Add<usize> for ByteOffset {
    type Output = Self;

    fn add(self, rhs: usize) -> Self::Output {
        Self(self.0.saturating_add(rhs))
    }
}

impl Sub<usize> for ByteOffset {
    type Output = Self;

    fn sub(self, rhs: usize) -> Self::Output {
        Self(self.0.saturating_sub(rhs))
    }
}

impl fmt::Display for ByteOffset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "byte@{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn char_boundary_floor_and_ceil_snap_around_multibyte_scalar() {
        let sample = "a🦀b"; // 'a' = 1 byte, '🦀' = 4 bytes (1..5), 'b' = 1 byte
        assert_eq!(ByteOffset::new(3).floor_char_boundary(sample), ByteOffset::new(1));
        assert_eq!(ByteOffset::new(3).ceil_char_boundary(sample), ByteOffset::new(5));
        assert!(ByteOffset::new(3).ensure_char_boundary(sample).is_err());
        assert_eq!(
            ByteOffset::new(5).ensure_char_boundary(sample).ok(),
            Some(ByteOffset::new(5))
        );
    }

    #[test]
    fn arithmetic_and_clamp_stay_within_bounds() {
        let off = ByteOffset::new(10).saturating_add(8).clamp_to_len(12);
        assert_eq!(off, ByteOffset::new(12));
        assert_eq!(off.abs_diff(ByteOffset::new(4)), 8);
    }
}
