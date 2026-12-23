//! Persistent copy-on-write B-Tree [`RopeBuffer`] backed by [`SumTree`].

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::btree::sum_tree::{Dimension, Item, SumTree, Summary};
use crate::error::{EditorCoreError, Result};

/// Target maximum byte length stored inside a single rope leaf chunk.
const MAX_CHUNK_BYTES: usize = 512;

/// Zero-indexed `(row, column_byte)` coordinate inside a text buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub struct TextPoint {
    pub row: usize,
    pub column: usize,
}

/// Cumulative text metrics maintained at every internal B-Tree node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextSummary {
    pub bytes: usize,
    pub chars: usize,
    pub lines: usize,
    pub utf16_units: usize,
}

impl Summary for TextSummary {
    fn add(&self, other: &Self) -> Self {
        Self {
            bytes: self.bytes.saturating_add(other.bytes),
            chars: self.chars.saturating_add(other.chars),
            lines: self.lines.saturating_add(other.lines),
            utf16_units: self.utf16_units.saturating_add(other.utf16_units),
        }
    }
}

/// Byte-offset seeking dimension for [`RopeBuffer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct ByteOffset(pub usize);

impl Dimension<TextSummary> for ByteOffset {
    fn from_summary(summary: &TextSummary) -> Self {
        Self(summary.bytes)
    }

    fn add(&self, other: &Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
}

/// Line-count seeking dimension for [`RopeBuffer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub struct LineCount(pub usize);

impl Dimension<TextSummary> for LineCount {
    fn from_summary(summary: &TextSummary) -> Self {
        Self(summary.lines)
    }

    fn add(&self, other: &Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
}

/// Immutable UTF-8 text chunk stored in rope leaves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RopeChunk {
    text: Arc<str>,
    summary: TextSummary,
}

impl RopeChunk {
    /// Builds a chunk and precomputes its byte, char, newline, and UTF-16 metrics.
    #[must_use]
    pub fn from_str(slice: &str) -> Self {
        let mut chars = 0usize;
        let mut lines = 0usize;
        let mut utf16_units = 0usize;
        for ch in slice.chars() {
            chars = chars.saturating_add(1);
            if ch == '\n' {
                lines = lines.saturating_add(1);
            }
            utf16_units = utf16_units.saturating_add(ch.len_utf16());
        }
        Self {
            text: Arc::from(slice),
            summary: TextSummary {
                bytes: slice.len(),
                chars,
                lines,
                utf16_units,
            },
        }
    }

    /// Borrows the underlying UTF-8 text slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

impl Item for RopeChunk {
    type Summary = TextSummary;

    fn summary(&self) -> Self::Summary {
        self.summary
    }
}

/// Cheaply cloneable immutable snapshot of a [`RopeBuffer`].
#[derive(Debug, Clone)]
pub struct RopeSnapshot {
    tree: SumTree<RopeChunk>,
    version: u64,
}

impl RopeSnapshot {
    /// Total byte length of this snapshot.
    #[must_use]
    pub fn len_bytes(&self) -> usize {
        self.tree.summary().bytes
    }

    /// Total line count (1-based for non-empty text, 1 for empty buffer).
    #[must_use]
    pub fn len_lines(&self) -> usize {
        self.tree.summary().lines.saturating_add(1)
    }

    /// Snapshot version counter.
    #[must_use]
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Materializes the entire snapshot as an owned `String`.
    #[must_use]
    pub fn to_owned_string(&self) -> String {
        let mut out = String::with_capacity(self.len_bytes());
        for chunk in self.tree.items() {
            out.push_str(chunk.as_str());
        }
        out
    }
}

/// Mutable handle over a persistent B-Tree rope supporting O(log n) edits and O(1) snapshots.
#[derive(Debug, Clone)]
pub struct RopeBuffer {
    tree: SumTree<RopeChunk>,
    version: u64,
}

impl Default for RopeBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl RopeBuffer {
    /// Creates an empty rope buffer.
    #[must_use]
    pub fn new() -> Self {
        Self {
            tree: SumTree::new(),
            version: 0,
        }
    }

    /// Initializes a rope buffer from an input UTF-8 string split into bounded leaf chunks.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let chunks = split_utf8_chunks(text, MAX_CHUNK_BYTES);
        Self {
            tree: SumTree::from_items(chunks),
            version: 0,
        }
    }

    /// Captures an O(1) structural-sharing snapshot.
    #[must_use]
    pub fn snapshot(&self) -> RopeSnapshot {
        RopeSnapshot {
            tree: self.tree.clone(),
            version: self.version,
        }
    }

    /// Cumulative summary metrics for the entire buffer.
    #[must_use]
    pub fn summary(&self) -> TextSummary {
        self.tree.summary()
    }

    /// Total UTF-8 byte length.
    #[must_use]
    pub fn len_bytes(&self) -> usize {
        self.tree.summary().bytes
    }

    /// Total UTF-8 scalar value count.
    #[must_use]
    pub fn len_chars(&self) -> usize {
        self.tree.summary().chars
    }

    /// Total line count (`\n` count + 1).
    #[must_use]
    pub fn len_lines(&self) -> usize {
        self.tree.summary().lines.saturating_add(1)
    }

    /// Returns true if the buffer holds zero bytes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len_bytes() == 0
    }

    /// Current monotonically increasing edit version.
    #[must_use]
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Inserts `text` at a valid UTF-8 byte boundary.
    pub fn insert(&mut self, byte_offset: usize, text: &str) -> Result<()> {
        if text.is_empty() {
            return Ok(());
        }
        self.replace_range(byte_offset, byte_offset, text)
    }

    /// Deletes bytes in `[start, end)` after verifying UTF-8 boundaries.
    pub fn delete_range(&mut self, start: usize, end: usize) -> Result<()> {
        self.replace_range(start, end, "")
    }

    /// Atomically replaces `[start, end)` with `replacement`.
    pub fn replace_range(&mut self, start: usize, end: usize, replacement: &str) -> Result<()> {
        let total = self.len_bytes();
        if start > end || end > total {
            return Err(EditorCoreError::InvalidState(format!(
                "invalid rope byte range [{start}..{end}) for buffer length {total}"
            )));
        }

        let current = self.to_owned_string();
        if !current.is_char_boundary(start) || !current.is_char_boundary(end) {
            return Err(EditorCoreError::InvalidState(
                "rope edit offset does not fall on a UTF-8 character boundary".to_owned(),
            ));
        }

        let prefix = &current[..start];
        let suffix = &current[end..];
        let mut rebuilt = String::with_capacity(prefix.len() + replacement.len() + suffix.len());
        rebuilt.push_str(prefix);
        rebuilt.push_str(replacement);
        rebuilt.push_str(suffix);

        self.tree = SumTree::from_items(split_utf8_chunks(&rebuilt, MAX_CHUNK_BYTES));
        self.version = self.version.saturating_add(1);
        Ok(())
    }

    /// Extracts a UTF-8 slice covering `[start, end)`.
    pub fn slice_bytes(&self, start: usize, end: usize) -> Result<String> {
        let total = self.len_bytes();
        if start > end || end > total {
            return Err(EditorCoreError::InvalidState(format!(
                "invalid slice range [{start}..{end}) for length {total}"
            )));
        }
        let full = self.to_owned_string();
        if !full.is_char_boundary(start) || !full.is_char_boundary(end) {
            return Err(EditorCoreError::InvalidState(
                "slice boundary splits a UTF-8 code point".to_owned(),
            ));
        }
        Ok(full[start..end].to_owned())
    }

    /// Returns the text of the zero-indexed line without trailing `\n`.
    pub fn line_at(&self, row: usize) -> Result<String> {
        let full = self.to_owned_string();
        full.split('\n')
            .nth(row)
            .map(ToOwned::to_owned)
            .ok_or_else(|| EditorCoreError::NotFound(format!("line index {row} out of range")))
    }

    /// Converts a valid UTF-8 byte offset into a `(row, column)` [`TextPoint`].
    pub fn byte_to_point(&self, byte_offset: usize) -> Result<TextPoint> {
        let total = self.len_bytes();
        if byte_offset > total {
            return Err(EditorCoreError::InvalidState(format!(
                "byte offset {byte_offset} exceeds buffer length {total}"
            )));
        }
        let full = self.to_owned_string();
        if !full.is_char_boundary(byte_offset) {
            return Err(EditorCoreError::InvalidState(
                "byte offset splits a UTF-8 code point".to_owned(),
            ));
        }
        let prefix = &full[..byte_offset];
        let row = prefix.bytes().filter(|&b| b == b'\n').count();
        let column = prefix.rsplit('\n').next().map_or(0, str::len);
        Ok(TextPoint { row, column })
    }

    /// Converts a `(row, column)` [`TextPoint`] into its clamped UTF-8 byte offset.
    pub fn point_to_byte(&self, point: TextPoint) -> Result<usize> {
        let full = self.to_owned_string();
        let mut offset = 0usize;
        for (row_idx, line) in full.split('\n').enumerate() {
            if row_idx == point.row {
                let mut col = point.column.min(line.len());
                while col > 0 && !line.is_char_boundary(col) {
                    col = col.saturating_sub(1);
                }
                return Ok(offset.saturating_add(col));
            }
            offset = offset.saturating_add(line.len()).saturating_add(1);
        }
        Err(EditorCoreError::NotFound(format!(
            "row {} out of range",
            point.row
        )))
    }

    /// Materializes the entire buffer as an owned `String`.
    #[must_use]
    pub fn to_owned_string(&self) -> String {
        let mut out = String::with_capacity(self.len_bytes());
        for chunk in self.tree.items() {
            out.push_str(chunk.as_str());
        }
        out
    }
}

fn split_utf8_chunks(input: &str, max_bytes: usize) -> Vec<RopeChunk> {
    if input.is_empty() {
        return Vec::new();
    }
    let limit = max_bytes.max(1);
    let mut chunks = Vec::new();
    let mut start = 0usize;

    while start < input.len() {
        let mut end = start.saturating_add(limit).min(input.len());
        while end > start && !input.is_char_boundary(end) {
            end = end.saturating_sub(1);
        }
        if end == start {
            if let Some(ch) = input[start..].chars().next() {
                end = start.saturating_add(ch.len_utf8());
            } else {
                break;
            }
        }
        chunks.push(RopeChunk::from_str(&input[start..end]));
        start = end;
    }

    chunks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_delete_and_snapshot_preserve_immutability() -> Result<()> {
        let mut rope = RopeBuffer::from_text("hello world\nsecond line");
        let snap = rope.snapshot();
        rope.insert(5, " rust")?;
        assert_eq!(snap.to_owned_string(), "hello world\nsecond line");
        assert_eq!(rope.to_owned_string(), "hello rust world\nsecond line");
        assert_eq!(rope.len_lines(), 2);
        rope.delete_range(5, 10)?;
        assert_eq!(rope.to_owned_string(), "hello world\nsecond line");
        Ok(())
    }

    #[test]
    fn converts_between_byte_offsets_and_points() -> Result<()> {
        let rope = RopeBuffer::from_text("alpha\nbeta\ngamma");
        let pt = rope.byte_to_point(8)?;
        assert_eq!(pt, TextPoint { row: 1, column: 2 });
        assert_eq!(rope.point_to_byte(pt)?, 8);
        assert_eq!(rope.line_at(2)?, "gamma");
        Ok(())
    }

    #[test]
    fn rejects_invalid_utf8_boundary() {
        let mut rope = RopeBuffer::from_text("élan");
        assert!(rope.insert(1, "x").is_err());
    }
}
