//! Module `editor_core::rope::utf8_boundary`.
//!
//! Domain responsibility: low-level UTF-8 byte boundary validation, floor/ceil
//! character snapping, multi-byte continuation byte inspection, and safe slicing
//! helpers preventing panics across chunked Rope leaf operations.

use crate::error::{EditorCoreError, Result};

/// Direction used when aligning an arbitrary byte index onto a UTF-8 char boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundarySnap {
    /// Snap backward (`<= offset`) to the start of the enclosing scalar value.
    Floor,
    /// Snap forward (`>= offset`) to the start of the next scalar value.
    Ceil,
}

/// Returns `true` if `byte` is a UTF-8 continuation byte (`10xxxxxx`).
#[must_use]
pub const fn is_utf8_continuation(byte: u8) -> bool {
    (byte as i8) < -64
}

/// Returns the expected UTF-8 sequence byte width (`1..=4`) from a leading byte, or `None` if invalid.
#[must_use]
pub const fn utf8_seq_width(first_byte: u8) -> Option<usize> {
    if first_byte < 0x80 {
        Some(1)
    } else if (first_byte & 0xE0) == 0xC0 {
        Some(2)
    } else if (first_byte & 0xF0) == 0xE0 {
        Some(3)
    } else if (first_byte & 0xF8) == 0xF0 {
        Some(4)
    } else {
        None
    }
}

/// Aligns `offset` to a valid UTF-8 character boundary within `text`.
#[must_use]
pub fn snap_byte_offset(text: &str, offset: usize, mode: BoundarySnap) -> usize {
    let clamped = offset.min(text.len());
    if text.is_char_boundary(clamped) {
        return clamped;
    }
    let mut pos = clamped;
    match mode {
        BoundarySnap::Floor => {
            while pos > 0 && !text.is_char_boundary(pos) {
                pos -= 1;
            }
        }
        BoundarySnap::Ceil => {
            while pos < text.len() && !text.is_char_boundary(pos) {
                pos += 1;
            }
        }
    }
    pos
}

/// Validates that `[start, end)` forms an ordered UTF-8 char-boundary slice within `text`.
pub fn validate_utf8_range(text: &str, start: usize, end: usize) -> Result<(usize, usize)> {
    if start > end || end > text.len() {
        return Err(EditorCoreError::InvalidState(format!(
            "byte range {start}..{end} out of bounds for len {}",
            text.len()
        )));
    }
    if !text.is_char_boundary(start) || !text.is_char_boundary(end) {
        return Err(EditorCoreError::InvalidState(format!(
            "byte range {start}..{end} splits a multi-byte UTF-8 character"
        )));
    }
    Ok((start, end))
}

/// Safely slices `text` after snapping `[start, end)` outward/inward to char boundaries.
#[must_use]
pub fn slice_snapped(text: &str, start: usize, end: usize) -> &str {
    let s = snap_byte_offset(text, start.min(end), BoundarySnap::Floor);
    let e = snap_byte_offset(text, start.max(end), BoundarySnap::Ceil);
    &text[s..e]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snaps_floor_ceil_and_validates_multibyte_boundaries() -> Result<()> {
        let text = "aé😀z";
        // 'a': 0..1, 'é': 1..3, '😀': 3..7, 'z': 7..8
        assert_eq!(snap_byte_offset(text, 2, BoundarySnap::Floor), 1);
        assert_eq!(snap_byte_offset(text, 2, BoundarySnap::Ceil), 3);
        assert_eq!(snap_byte_offset(text, 5, BoundarySnap::Floor), 3);
        assert_eq!(snap_byte_offset(text, 5, BoundarySnap::Ceil), 7);
        assert_eq!(slice_snapped(text, 2, 5), "é😀");
        assert!(validate_utf8_range(text, 1, 7).is_ok());
        assert!(validate_utf8_range(text, 2, 7).is_err());
        assert_eq!(utf8_seq_width(0xF0), Some(4));
        assert!(is_utf8_continuation(0x80));
        Ok(())
    }
}
