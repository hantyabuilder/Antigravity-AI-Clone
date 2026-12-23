//! Module `editor_core::rope::snapshot`.
//!
//! Domain responsibility: immutable, versioned `RopeSnapshot` built on `Arc`
//! chunks for lock-free concurrent reads (LSP sync, highlighting, and search).

use crate::error::{EditorCoreError, Result};
use crate::rope::chunk::{ChunkPoint, ChunkSummary, MAX_CHUNK_BYTES, RopeChunk, chunk_text};
use std::sync::Arc;

/// Immutable, thread-safe snapshot of a document buffer at a monotonic version.
#[derive(Debug, Clone)]
pub struct RopeSnapshot {
    version: u64,
    chunks: Arc<[RopeChunk]>,
    prefix_bytes: Arc<[usize]>,
    prefix_lines: Arc<[usize]>,
    total: ChunkSummary,
}

impl RopeSnapshot {
    /// Builds a new snapshot from raw UTF-8 text using the default chunk size.
    #[must_use]
    pub fn from_text(version: u64, text: &str) -> Self {
        Self::from_chunks(version, chunk_text(text, MAX_CHUNK_BYTES))
    }

    /// Builds a snapshot from pre-split [`RopeChunk`] entries and precomputes prefix tables.
    #[must_use]
    pub fn from_chunks(version: u64, chunks: Vec<RopeChunk>) -> Self {
        let mut prefix_bytes = Vec::with_capacity(chunks.len() + 1);
        let mut prefix_lines = Vec::with_capacity(chunks.len() + 1);
        let mut total = ChunkSummary::default();
        prefix_bytes.push(0);
        prefix_lines.push(0);
        for chunk in &chunks {
            total = total.add(chunk.summary());
            prefix_bytes.push(total.bytes);
            prefix_lines.push(total.lines);
        }
        Self {
            version,
            chunks: Arc::from(chunks),
            prefix_bytes: Arc::from(prefix_bytes),
            prefix_lines: Arc::from(prefix_lines),
            total,
        }
    }

    /// Monotonic document version associated with this snapshot.
    #[must_use]
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Total byte length.
    #[must_use]
    pub fn len_bytes(&self) -> usize {
        self.total.bytes
    }

    /// Total Unicode scalar values.
    #[must_use]
    pub fn len_chars(&self) -> usize {
        self.total.chars
    }

    /// Total UTF-16 code units (for LSP compatibility).
    #[must_use]
    pub fn len_utf16(&self) -> usize {
        self.total.utf16_units
    }

    /// Total number of logical lines (`newline_count + 1`).
    #[must_use]
    pub fn line_count(&self) -> usize {
        self.total.lines.saturating_add(1)
    }

    /// Returns true if the snapshot holds zero bytes.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.total.bytes == 0
    }

    /// Materializes the full text of the snapshot.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = String::with_capacity(self.total.bytes);
        for chunk in self.chunks.iter() {
            out.push_str(chunk.as_str());
        }
        out
    }

    /// Extracts a UTF-8 slice for `[start_byte, end_byte)`.
    pub fn slice_bytes(&self, start_byte: usize, end_byte: usize) -> Result<String> {
        if start_byte > end_byte || end_byte > self.total.bytes {
            return Err(EditorCoreError::InvalidState(format!(
                "invalid snapshot slice range {start_byte}..{end_byte} (len {})",
                self.total.bytes
            )));
        }
        if start_byte == end_byte {
            return Ok(String::new());
        }
        let mut out = String::with_capacity(end_byte - start_byte);
        let first_idx = self.locate_chunk_by_byte(start_byte);
        for idx in first_idx..self.chunks.len() {
            let chunk_start = self.prefix_bytes[idx];
            let chunk_end = self.prefix_bytes[idx + 1];
            if chunk_start >= end_byte {
                break;
            }
            let local_start = start_byte.saturating_sub(chunk_start);
            let local_end = (end_byte - chunk_start).min(chunk_end - chunk_start);
            let text = self.chunks[idx].as_str();
            if !text.is_char_boundary(local_start) || !text.is_char_boundary(local_end) {
                return Err(EditorCoreError::InvalidState(
                    "snapshot slice does not align with UTF-8 char boundaries".to_owned(),
                ));
            }
            out.push_str(&text[local_start..local_end]);
        }
        Ok(out)
    }

    /// Converts a document byte offset into a `(row, col)` point in O(log chunks).
    #[must_use]
    pub fn byte_to_point(&self, byte_offset: usize) -> ChunkPoint {
        if self.chunks.is_empty() {
            return ChunkPoint::default();
        }
        let clamped = byte_offset.min(self.total.bytes);
        let idx = self.locate_chunk_by_byte(clamped);
        let base_byte = self.prefix_bytes[idx];
        let base_row = self.prefix_lines[idx];
        let local = self.chunks[idx].byte_to_point(clamped.saturating_sub(base_byte));
        let col = if local.row == 0 {
            self.prefix_col_before(idx).saturating_add(local.col)
        } else {
            local.col
        };
        ChunkPoint {
            row: base_row.saturating_add(local.row),
            col,
        }
    }

    /// Returns the text of zero-based line `line_idx` without its trailing `\n`.
    pub fn line_text(&self, line_idx: usize) -> Result<String> {
        if line_idx >= self.line_count() {
            return Err(EditorCoreError::NotFound(format!("line {line_idx}")));
        }
        let start = self.line_start_byte(line_idx);
        let end = if line_idx + 1 < self.line_count() {
            self.line_start_byte(line_idx + 1)
        } else {
            self.total.bytes
        };
        let mut slice = self.slice_bytes(start, end)?;
        if slice.ends_with('\n') {
            slice.pop();
        }
        if slice.ends_with('\r') {
            slice.pop();
        }
        Ok(slice)
    }

    /// Finds the starting byte offset of zero-based line `line_idx`.
    #[must_use]
    pub fn line_start_byte(&self, line_idx: usize) -> usize {
        if line_idx == 0 || self.chunks.is_empty() {
            return 0;
        }
        let target_row = line_idx.min(self.line_count().saturating_sub(1));
        let mut lo = 0usize;
        let mut hi = self.chunks.len();
        while lo + 1 < hi {
            let mid = lo + (hi - lo) / 2;
            if self.prefix_lines[mid] < target_row {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let base_row = self.prefix_lines[lo];
        let base_byte = self.prefix_bytes[lo];
        let rel_row = target_row.saturating_sub(base_row);
        base_byte.saturating_add(self.chunks[lo].point_to_byte(ChunkPoint { row: rel_row, col: 0 }))
    }

    fn locate_chunk_by_byte(&self, byte_offset: usize) -> usize {
        let mut lo = 0usize;
        let mut hi = self.chunks.len();
        while lo + 1 < hi {
            let mid = lo + (hi - lo) / 2;
            if self.prefix_bytes[mid] <= byte_offset {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        lo
    }

    fn prefix_col_before(&self, idx: usize) -> usize {
        let mut col = 0usize;
        let mut cursor = idx;
        while cursor > 0 {
            cursor -= 1;
            let s = self.chunks[cursor].summary();
            col = col.saturating_add(s.last_line_bytes);
            if s.lines > 0 {
                break;
            }
        }
        col
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_slices_and_maps_lines_across_chunks() -> Result<()> {
        let text = "alpha\nbeta\ngamma\ndelta";
        let chunks = chunk_text(text, 6);
        let snap = RopeSnapshot::from_chunks(7, chunks);
        assert_eq!(snap.version(), 7);
        assert_eq!(snap.line_count(), 4);
        assert_eq!(snap.text(), text);
        assert_eq!(snap.line_text(0)?, "alpha");
        assert_eq!(snap.line_text(1)?, "beta");
        assert_eq!(snap.line_text(2)?, "gamma");
        assert_eq!(snap.line_text(3)?, "delta");
        assert_eq!(snap.slice_bytes(6, 10)?, "beta");
        assert_eq!(snap.byte_to_point(8), ChunkPoint { row: 1, col: 2 });
        Ok(())
    }
}
