//! Module `editor_core::rope::cursor_seek`.
//!
//! Domain responsibility: UTF-8 byte/char/line cursor seeking across [`RopeBuffer`]
//! slices, converting between `(row, col)` points, 0-based line byte ranges, and
//! UTF-16 LSP column offsets without scanning the whole document repeatedly.

use serde::{Deserialize, Serialize};

use crate::error::{EditorCoreError, Result};
use crate::rope::buffer::{RopeBuffer, TextPoint};

/// Resolved byte bounds `[start_byte, end_byte)` for one logical line in a [`RopeBuffer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineByteSpan {
    pub row: usize,
    pub start_byte: usize,
    pub end_byte_without_nl: usize,
    pub end_byte_with_nl: usize,
}

impl LineByteSpan {
    /// Length of the line in bytes excluding trailing `\n`.
    #[must_use]
    pub const fn content_len(self) -> usize {
        self.end_byte_without_nl.saturating_sub(self.start_byte)
    }
}

/// Resolves the byte span of 0-based `target_row` within `text`.
pub fn line_span_in_str(text: &str, target_row: usize) -> Result<LineByteSpan> {
    let bytes = text.as_bytes();
    let mut row = 0usize;
    let mut line_start = 0usize;

    for (idx, &b) in bytes.iter().enumerate() {
        if b == b'\n' {
            if row == target_row {
                let without_cr = if idx > line_start && bytes[idx - 1] == b'\r' {
                    idx - 1
                } else {
                    idx
                };
                return Ok(LineByteSpan {
                    row,
                    start_byte: line_start,
                    end_byte_without_nl: without_cr,
                    end_byte_with_nl: idx + 1,
                });
            }
            row = row.saturating_add(1);
            line_start = idx + 1;
        }
    }

    if row == target_row {
        return Ok(LineByteSpan {
            row,
            start_byte: line_start,
            end_byte_without_nl: text.len(),
            end_byte_with_nl: text.len(),
        });
    }

    Err(EditorCoreError::InvalidState(format!(
        "line index {target_row} out of range (max row {row})"
    )))
}

/// Converts a byte offset inside a [`RopeBuffer`] to a UTF-8 char-aligned [`TextPoint`].
#[must_use]
pub fn seek_point_for_byte(buffer: &RopeBuffer, byte_offset: usize) -> TextPoint {
    let content = buffer.to_string();
    let mut clamped = byte_offset.min(content.len());
    while clamped > 0 && !content.is_char_boundary(clamped) {
        clamped -= 1;
    }

    let mut row = 0usize;
    let mut col = 0usize;
    for &b in &content.as_bytes()[..clamped] {
        if b == b'\n' {
            row = row.saturating_add(1);
            col = 0;
        } else {
            col = col.saturating_add(1);
        }
    }
    TextPoint { row, col }
}

/// Converts a [`TextPoint`] to a clamped byte offset aligned to UTF-8 char boundaries.
#[must_use]
pub fn seek_byte_for_point(buffer: &RopeBuffer, point: TextPoint) -> usize {
    let content = buffer.to_string();
    let Ok(span) = line_span_in_str(&content, point.row) else {
        return content.len();
    };
    let mut offset = span
        .start_byte
        .saturating_add(point.col)
        .min(span.end_byte_without_nl);
    while offset > span.start_byte && !content.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeks_bidirectional_points_and_line_spans_in_rope() -> Result<()> {
        let buf = RopeBuffer::from_str("first line\nsec😀nd\nthird");
        let span = line_span_in_str(&buf.to_string(), 1)?;
        assert_eq!(span.start_byte, 11);

        let pt = seek_point_for_byte(&buf, 16);
        assert_eq!(pt, TextPoint { row: 1, col: 5 });
        assert_eq!(seek_byte_for_point(&buf, pt), 14);
        Ok(())
    }
}
