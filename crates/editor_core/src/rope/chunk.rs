//! Module `editor_core::rope::chunk`.
//!
//! Domain responsibility: UTF-8-safe bounded Rope leaf chunk carrying
//! precomputed byte, char, UTF-16, and line-break metrics for fast indexing.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};

/// Default soft upper bound for a single Rope leaf chunk in bytes.
pub const MAX_CHUNK_BYTES: usize = 1024;

/// Zero-based line/UTF-8 column coordinate within a chunk or rope.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub struct ChunkPoint {
    pub row: usize,
    pub col: usize,
}

/// Cached structural metrics summarizing a [`RopeChunk`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ChunkSummary {
    pub bytes: usize,
    pub chars: usize,
    pub utf16_units: usize,
    pub lines: usize,
    pub last_line_bytes: usize,
}

impl ChunkSummary {
    /// Computes summary metrics for an arbitrary UTF-8 string slice.
    #[must_use]
    pub fn from_str(text: &str) -> Self {
        let mut chars = 0usize;
        let mut utf16_units = 0usize;
        let mut lines = 0usize;
        let mut last_line_bytes = 0usize;
        for ch in text.chars() {
            chars = chars.saturating_add(1);
            utf16_units = utf16_units.saturating_add(ch.len_utf16());
            if ch == '\n' {
                lines = lines.saturating_add(1);
                last_line_bytes = 0;
            } else {
                last_line_bytes = last_line_bytes.saturating_add(ch.len_utf8());
            }
        }
        Self {
            bytes: text.len(),
            chars,
            utf16_units,
            lines,
            last_line_bytes,
        }
    }

    /// Combines two adjacent chunk summaries in sequence.
    #[must_use]
    pub fn add(self, right: Self) -> Self {
        let last_line_bytes = if right.lines == 0 {
            self.last_line_bytes.saturating_add(right.last_line_bytes)
        } else {
            right.last_line_bytes
        };
        Self {
            bytes: self.bytes.saturating_add(right.bytes),
            chars: self.chars.saturating_add(right.chars),
            utf16_units: self.utf16_units.saturating_add(right.utf16_units),
            lines: self.lines.saturating_add(right.lines),
            last_line_bytes,
        }
    }
}

/// Immutable-friendly UTF-8 leaf chunk storing cached text metrics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RopeChunk {
    text: String,
    summary: ChunkSummary,
}

impl RopeChunk {
    /// Creates a new chunk and computes its summary metrics.
    #[must_use]
    pub fn new(text: String) -> Self {
        let summary = ChunkSummary::from_str(&text);
        Self { text, summary }
    }

    /// Returns the underlying UTF-8 text slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Returns the cached summary metrics for this chunk.
    #[must_use]
    pub fn summary(&self) -> ChunkSummary {
        self.summary
    }

    /// Returns true if this chunk holds no bytes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Appends text to the chunk and updates cached metrics.
    pub fn push_str(&mut self, extra: &str) {
        if extra.is_empty() {
            return;
        }
        let delta = ChunkSummary::from_str(extra);
        self.text.push_str(extra);
        self.summary = self.summary.add(delta);
    }

    /// Splits the chunk at a validated UTF-8 character boundary into `(left, right)`.
    pub fn split_at_byte(&self, byte_offset: usize) -> Result<(Self, Self)> {
        if byte_offset > self.text.len() || !self.text.is_char_boundary(byte_offset) {
            return Err(EditorCoreError::InvalidState(format!(
                "byte offset {byte_offset} is not a valid char boundary"
            )));
        }
        let left = Self::new(self.text[..byte_offset].to_owned());
        let right = Self::new(self.text[byte_offset..].to_owned());
        Ok((left, right))
    }

    /// Converts a local byte offset into a `(row, col)` point.
    #[must_use]
    pub fn byte_to_point(&self, byte_offset: usize) -> ChunkPoint {
        let clamped = byte_offset.min(self.text.len());
        let mut row = 0usize;
        let mut col = 0usize;
        for (idx, b) in self.text.bytes().enumerate() {
            if idx >= clamped {
                break;
            }
            if b == b'\n' {
                row = row.saturating_add(1);
                col = 0;
            } else {
                col = col.saturating_add(1);
            }
        }
        ChunkPoint { row, col }
    }

    /// Converts a local `(row, col)` point into a clamped UTF-8 byte offset.
    #[must_use]
    pub fn point_to_byte(&self, target: ChunkPoint) -> usize {
        let mut row = 0usize;
        let mut col = 0usize;
        for (idx, b) in self.text.bytes().enumerate() {
            if row == target.row && col >= target.col {
                return idx;
            }
            if b == b'\n' {
                if row == target.row {
                    return idx;
                }
                row = row.saturating_add(1);
                col = 0;
            } else {
                col = col.saturating_add(1);
            }
        }
        self.text.len()
    }
}

/// Splits an arbitrary UTF-8 string into char-boundary-aligned chunks capped at `max_bytes`.
#[must_use]
pub fn chunk_text(input: &str, max_bytes: usize) -> Vec<RopeChunk> {
    if input.is_empty() {
        return Vec::new();
    }
    let limit = max_bytes.max(4);
    let mut chunks = Vec::new();
    let mut start = 0usize;
    while start < input.len() {
        let mut end = (start.saturating_add(limit)).min(input.len());
        while end > start && !input.is_char_boundary(end) {
            end -= 1;
        }
        if end == start {
            if let Some(ch) = input[start..].chars().next() {
                end = start + ch.len_utf8();
            } else {
                break;
            }
        }
        chunks.push(RopeChunk::new(input[start..end].to_owned()));
        start = end;
    }
    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_add_and_utf8_chunk_split_are_exact() -> Result<()> {
        let text = "hello\nwörld😀\nend";
        let chunks = chunk_text(text, 7);
        let combined = chunks
            .iter()
            .fold(ChunkSummary::default(), |acc, c| acc.add(c.summary()));
        assert_eq!(combined, ChunkSummary::from_str(text));

        let c = RopeChunk::new("a😀b\ncd".to_owned());
        let (l, r) = c.split_at_byte(5)?;
        assert_eq!(l.as_str(), "a😀");
        assert_eq!(r.as_str(), "b\ncd");
        assert_eq!(c.byte_to_point(7), ChunkPoint { row: 1, col: 0 });
        assert_eq!(c.point_to_byte(ChunkPoint { row: 1, col: 1 }), 8);
        assert!(c.split_at_byte(2).is_err());
        Ok(())
    }
}
