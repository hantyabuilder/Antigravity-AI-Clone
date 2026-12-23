//! Module `editor_core::rope::utf16_map`.
//!
//! Domain responsibility: bidirectional conversion between UTF-8 byte offsets /
//! `(line, byte_col)` coordinates and LSP-compatible UTF-16 code-unit offsets and
//! points, preserving surrogate-pair fidelity.

use serde::{Deserialize, Serialize};

use crate::error::{EditorCoreError, Result};
use crate::rope::point::Point;

/// Zero-based UTF-16 code-unit offset measured from buffer start.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct Utf16Offset(pub usize);

impl Utf16Offset {
    /// Creates a [`Utf16Offset`] from raw code-unit count.
    #[must_use]
    pub const fn new(units: usize) -> Self {
        Self(units)
    }

    /// Returns the raw UTF-16 code-unit count.
    #[must_use]
    pub const fn as_usize(self) -> usize {
        self.0
    }
}

/// Zero-based `(line, utf16_col)` position used across LSP 3.17 wire payloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct Utf16Point {
    pub row: u32,
    pub column: u32,
}

impl Utf16Point {
    /// Constructs a new UTF-16 point.
    #[must_use]
    pub const fn new(row: u32, column: u32) -> Self {
        Self { row, column }
    }
}

/// Counts total UTF-16 code units spanned by `text`.
#[must_use]
pub fn utf16_len(text: &str) -> usize {
    text.chars().map(char::len_utf16).sum()
}

/// Converts a UTF-8 `byte_offset` within `text` into a [`Utf16Offset`].
pub fn byte_offset_to_utf16(text: &str, byte_offset: usize) -> Result<Utf16Offset> {
    if byte_offset > text.len() {
        return Err(EditorCoreError::OutOfBounds {
            offset: byte_offset,
            length: text.len(),
        });
    }
    if !text.is_char_boundary(byte_offset) {
        return Err(EditorCoreError::InvalidUtf8Boundary(byte_offset));
    }
    Ok(Utf16Offset(utf16_len(&text[..byte_offset])))
}

/// Converts a [`Utf16Offset`] inside `text` back to the exact UTF-8 byte offset.
///
/// If `utf16_offset` lands on the trailing surrogate of a 4-byte UTF-8 sequence,
/// it snaps safely to the start byte of that character.
pub fn utf16_to_byte_offset(text: &str, utf16_offset: Utf16Offset) -> Result<usize> {
    let total = utf16_len(text);
    if utf16_offset.0 > total {
        return Err(EditorCoreError::OutOfBounds {
            offset: utf16_offset.0,
            length: total,
        });
    }

    let mut seen_units = 0usize;
    for (byte_idx, ch) in text.char_indices() {
        if seen_units >= utf16_offset.0 {
            return Ok(byte_idx);
        }
        let next_units = seen_units + ch.len_utf16();
        if next_units > utf16_offset.0 {
            return Ok(byte_idx);
        }
        seen_units = next_units;
    }

    Ok(text.len())
}

/// Converts a UTF-8 `(row, byte_col)` [`Point`] inside a multi-line `document` into [`Utf16Point`].
pub fn point_to_utf16(document: &str, point: Point) -> Result<Utf16Point> {
    let line = nth_line(document, point.row)?;
    let col_bytes = point.column as usize;
    let utf16_col = byte_offset_to_utf16(line, col_bytes)?;
    let column = u32::try_from(utf16_col.0).map_err(|_| EditorCoreError::OutOfBounds {
        offset: utf16_col.0,
        length: u32::MAX as usize,
    })?;
    Ok(Utf16Point::new(point.row, column))
}

/// Converts a [`Utf16Point`] inside `document` back into a UTF-8 `(row, byte_col)` [`Point`].
pub fn utf16_to_point(document: &str, utf16_point: Utf16Point) -> Result<Point> {
    let line = nth_line(document, utf16_point.row)?;
    let byte_col = utf16_to_byte_offset(line, Utf16Offset(utf16_point.column as usize))?;
    let column = u32::try_from(byte_col).map_err(|_| EditorCoreError::OutOfBounds {
        offset: byte_col,
        length: u32::MAX as usize,
    })?;
    Ok(Point::new(utf16_point.row, column))
}

fn nth_line(document: &str, target_row: u32) -> Result<&str> {
    let mut current_row = 0u32;
    let mut line_start = 0usize;

    for (idx, byte) in document.bytes().enumerate() {
        if byte == b'\n' {
            if current_row == target_row {
                let end = if idx > line_start && document.as_bytes()[idx - 1] == b'\r' {
                    idx - 1
                } else {
                    idx
                };
                return Ok(&document[line_start..end]);
            }
            current_row = current_row.saturating_add(1);
            line_start = idx + 1;
        }
    }

    if current_row == target_row {
        let tail = &document[line_start..];
        Ok(tail.strip_suffix('\r').unwrap_or(tail))
    } else {
        Err(EditorCoreError::OutOfBounds {
            offset: target_row as usize,
            length: (current_row as usize).saturating_add(1),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surrogate_pair_round_trip() {
        let doc = "let x = \"🚀\";\nlet y = 1;";
        let byte_after_rocket = "let x = \"🚀".len();
        let u16_off = byte_offset_to_utf16(doc, byte_after_rocket).ok();
        assert_eq!(u16_off, Some(Utf16Offset(11))); // 9 ASCII + 2 UTF-16 units for 🚀
        assert_eq!(
            utf16_to_byte_offset(doc, Utf16Offset(11)).ok(),
            Some(byte_after_rocket)
        );
        // Landing mid-surrogate snaps to start byte of 🚀
        assert_eq!(
            utf16_to_byte_offset(doc, Utf16Offset(10)).ok(),
            Some("let x = \"".len())
        );
    }

    #[test]
    fn multiline_point_conversion_handles_crlf() {
        let doc = "alpha\r\n🦀beta";
        let utf16_pt = point_to_utf16(doc, Point::new(1, 5)).ok();
        assert_eq!(utf16_pt, Some(Utf16Point::new(1, 3)));
        assert_eq!(
            utf16_to_point(doc, Utf16Point::new(1, 3)).ok(),
            Some(Point::new(1, 5))
        );
    }
}
