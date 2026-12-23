//! Module `editor_core::rope::line_index`.
//!
//! Domain responsibility: fast LF/CRLF line-start offset index with O(log N)
//! byte <-> `(line, col)` conversions, incremental edit patching, and UTF-16
//! column mapping for LSP synchronization.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};
use std::ops::Range;

/// Zero-based line and UTF-8 byte-column position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
pub struct LineCol {
    pub line: usize,
    pub col: usize,
}

/// Maintains sorted byte offsets for the start of every logical line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineIndex {
    starts: Vec<usize>,
    text_len: usize,
}

impl LineIndex {
    /// Scans `text` and constructs a complete line-start table.
    #[must_use]
    pub fn new(text: &str) -> Self {
        let mut starts = vec![0];
        for (idx, b) in text.bytes().enumerate() {
            if b == b'\n' {
                starts.push(idx + 1);
            }
        }
        Self {
            starts,
            text_len: text.len(),
        }
    }

    /// Incrementally updates line starts after replacing `old_range` in the document
    /// with `replacement`, avoiding a full-buffer rescan for localized edits.
    pub fn apply_edit(&mut self, old_range: Range<usize>, replacement: &str) -> Result<()> {
        if old_range.start > old_range.end || old_range.end > self.text_len {
            return Err(EditorCoreError::InvalidState(format!(
                "edit range {}..{} out of bounds (len {})",
                old_range.start, old_range.end, self.text_len
            )));
        }

        let delta = (replacement.len() as isize) - ((old_range.end - old_range.start) as isize);

        // Locate line starts strictly inside `(old_range.start, old_range.end]`.
        let remove_from = self
            .starts
            .partition_point(|&offset| offset <= old_range.start);
        let remove_to = self
            .starts
            .partition_point(|&offset| offset <= old_range.end);

        // Shift all line starts after the edited range.
        for offset in &mut self.starts[remove_to..] {
            let shifted = (*offset as isize) + delta;
            *offset = shifted.max(0) as usize;
        }

        // Compute new line starts produced inside `replacement`.
        let mut inserted = Vec::new();
        for (idx, b) in replacement.bytes().enumerate() {
            if b == b'\n' {
                inserted.push(old_range.start.saturating_add(idx + 1));
            }
        }

        self.starts.splice(remove_from..remove_to, inserted);
        let next_len = (self.text_len as isize) + delta;
        self.text_len = next_len.max(0) as usize;
        Ok(())
    }

    /// Number of logical lines tracked by this index.
    #[must_use]
    pub fn line_count(&self) -> usize {
        self.starts.len()
    }

    /// Total byte length reflected by this index.
    #[must_use]
    pub fn text_len(&self) -> usize {
        self.text_len
    }

    /// Returns the starting byte offset of zero-based `line`.
    pub fn line_start(&self, line: usize) -> Result<usize> {
        self.starts
            .get(line)
            .copied()
            .ok_or_else(|| EditorCoreError::NotFound(format!("line {line}")))
    }

    /// Returns the byte range of `line` excluding a trailing `\n` or `\r\n` if `text` is provided.
    pub fn line_range(&self, line: usize, text: Option<&str>) -> Result<Range<usize>> {
        let start = self.line_start(line)?;
        let raw_end = self.starts.get(line + 1).copied().unwrap_or(self.text_len);
        let mut end = raw_end;
        if let Some(src) = text {
            let slice = src.get(start..raw_end).unwrap_or("");
            if slice.ends_with("\r\n") {
                end = end.saturating_sub(2);
            } else if slice.ends_with('\n') {
                end = end.saturating_sub(1);
            }
        }
        Ok(start..end)
    }

    /// Converts a byte offset into zero-based `(line, byte_col)` in O(log lines).
    #[must_use]
    pub fn byte_to_line_col(&self, byte_offset: usize) -> LineCol {
        let clamped = byte_offset.min(self.text_len);
        let line = self
            .starts
            .partition_point(|&start| start <= clamped)
            .saturating_sub(1);
        let start = self.starts.get(line).copied().unwrap_or(0);
        LineCol {
            line,
            col: clamped.saturating_sub(start),
        }
    }

    /// Converts a `(line, byte_col)` coordinate into a validated byte offset.
    pub fn line_col_to_byte(&self, pos: LineCol) -> Result<usize> {
        let start = self.line_start(pos.line)?;
        let limit = self.starts.get(pos.line + 1).copied().unwrap_or(self.text_len);
        Ok(start.saturating_add(pos.col).min(limit))
    }

    /// Converts a byte offset into `(line, utf16_col)` using `text`.
    pub fn byte_to_utf16_pos(&self, text: &str, byte_offset: usize) -> Result<(u32, u32)> {
        let lc = self.byte_to_line_col(byte_offset);
        let start = self.line_start(lc.line)?;
        let end = byte_offset.min(text.len());
        let slice = text.get(start..end).ok_or_else(|| {
            EditorCoreError::InvalidState("byte offset is not on a UTF-8 boundary".to_owned())
        })?;
        let utf16_col: usize = slice.chars().map(char::len_utf16).sum();
        Ok((
            u32::try_from(lc.line)
                .map_err(|_| EditorCoreError::InvalidState("line index overflow".to_owned()))?,
            u32::try_from(utf16_col)
                .map_err(|_| EditorCoreError::InvalidState("utf16 col overflow".to_owned()))?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incremental_edit_matches_full_rescan() -> Result<()> {
        let mut doc = "one\ntwo\nthree\nfour".to_owned();
        let mut index = LineIndex::new(&doc);
        assert_eq!(index.line_count(), 4);

        let range = 4..7; // "two"
        let rep = "two_a\ntwo_b\ntwo_c";
        index.apply_edit(range.clone(), rep)?;
        doc.replace_range(range, rep);

        let fresh = LineIndex::new(&doc);
        assert_eq!(index, fresh);
        assert_eq!(index.line_range(1, Some(&doc))?, 4..9);
        assert_eq!(index.byte_to_line_col(10), LineCol { line: 2, col: 0 });
        Ok(())
    }

    #[test]
    fn computes_utf16_column_for_multibyte_line() -> Result<()> {
        let doc = "hi\na😀b";
        let index = LineIndex::new(doc);
        assert_eq!(index.byte_to_utf16_pos(doc, 8)?, (1, 3));
        Ok(())
    }
}
