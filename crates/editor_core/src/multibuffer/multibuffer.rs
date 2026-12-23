//! Composite [`MultiBuffer`] stitching excerpts from multiple files into one coordinate space.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{EditorCoreError, Result};
use crate::rope::buffer::RopeBuffer;

/// Identifier assigned to an inserted excerpt within a [`MultiBuffer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ExcerptId(pub u64);

/// Line-range slice referencing a specific source file inside a [`MultiBuffer`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BufferExcerpt {
    pub id: ExcerptId,
    pub path: String,
    pub start_row: usize,
    pub end_row_exclusive: usize,
    pub context_before: usize,
    pub context_after: usize,
}

impl BufferExcerpt {
    /// Total visible source rows contributed by this excerpt (excluding header row).
    #[must_use]
    pub fn line_count(&self) -> usize {
        self.end_row_exclusive.saturating_sub(self.start_row)
    }
}

/// Resolved source coordinate produced when mapping a composite display row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MultiBufferRow {
    Header { excerpt_id: ExcerptId, path: String },
    Content { excerpt_id: ExcerptId, path: String, local_row: usize, text: String },
}

/// Composite buffer powering search results, diagnostics views, and multi-file diffs.
#[derive(Debug, Default)]
pub struct MultiBuffer {
    buffers: BTreeMap<String, RopeBuffer>,
    excerpts: Vec<BufferExcerpt>,
    next_excerpt_id: u64,
}

impl MultiBuffer {
    /// Creates an empty composite buffer.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers or replaces the backing [`RopeBuffer`] for `path`.
    pub fn register_buffer(&mut self, path: impl Into<String>, buffer: RopeBuffer) {
        self.buffers.insert(path.into(), buffer);
    }

    /// Appends an excerpt spanning `[start_row, end_row_exclusive)` of a registered buffer.
    pub fn push_excerpt(
        &mut self,
        path: &str,
        start_row: usize,
        end_row_exclusive: usize,
        context_lines: usize,
    ) -> Result<ExcerptId> {
        let buffer = self.buffers.get(path).ok_or_else(|| {
            EditorCoreError::NotFound(format!("backing buffer '{path}' not registered"))
        })?;
        let total_lines = buffer.len_lines();
        if start_row >= end_row_exclusive || end_row_exclusive > total_lines {
            return Err(EditorCoreError::InvalidState(format!(
                "invalid excerpt range [{start_row}..{end_row_exclusive}) for {total_lines} lines"
            )));
        }

        let clamped_start = start_row.saturating_sub(context_lines);
        let clamped_end = end_row_exclusive.saturating_add(context_lines).min(total_lines);
        let id = ExcerptId(self.next_excerpt_id);
        self.next_excerpt_id = self.next_excerpt_id.saturating_add(1);

        self.excerpts.push(BufferExcerpt {
            id,
            path: path.to_owned(),
            start_row: clamped_start,
            end_row_exclusive: clamped_end,
            context_before: start_row.saturating_sub(clamped_start),
            context_after: clamped_end.saturating_sub(end_row_exclusive),
        });
        Ok(id)
    }

    /// Expands an existing excerpt by `extra_lines` on both sides within file bounds.
    pub fn expand_excerpt(&mut self, id: ExcerptId, extra_lines: usize) -> Result<()> {
        let excerpt = self
            .excerpts
            .iter_mut()
            .find(|e| e.id == id)
            .ok_or_else(|| EditorCoreError::NotFound(format!("excerpt {} not found", id.0)))?;
        let buffer = self.buffers.get(&excerpt.path).ok_or_else(|| {
            EditorCoreError::NotFound(format!("backing buffer '{}' not registered", excerpt.path))
        })?;
        let total_lines = buffer.len_lines();
        excerpt.start_row = excerpt.start_row.saturating_sub(extra_lines);
        excerpt.end_row_exclusive = excerpt
            .end_row_exclusive
            .saturating_add(extra_lines)
            .min(total_lines);
        Ok(())
    }

    /// Removes an excerpt by identifier.
    pub fn remove_excerpt(&mut self, id: ExcerptId) -> bool {
        let before = self.excerpts.len();
        self.excerpts.retain(|e| e.id != id);
        self.excerpts.len() != before
    }

    /// Total display rows including one header row per excerpt.
    #[must_use]
    pub fn total_display_rows(&self) -> usize {
        self.excerpts.iter().map(|e| 1 + e.line_count()).sum()
    }

    /// Maps a global display row index back to its file header or content line.
    pub fn resolve_display_row(&self, display_row: usize) -> Result<MultiBufferRow> {
        let mut cursor = 0usize;
        for excerpt in &self.excerpts {
            if display_row == cursor {
                return Ok(MultiBufferRow::Header {
                    excerpt_id: excerpt.id,
                    path: excerpt.path.clone(),
                });
            }
            let content_start = cursor + 1;
            let content_end = content_start + excerpt.line_count();
            if display_row < content_end {
                let local_row = excerpt.start_row + (display_row - content_start);
                let buffer = self.buffers.get(&excerpt.path).ok_or_else(|| {
                    EditorCoreError::NotFound(format!("buffer '{}' missing", excerpt.path))
                })?;
                let text = buffer.line_at(local_row)?;
                return Ok(MultiBufferRow::Content {
                    excerpt_id: excerpt.id,
                    path: excerpt.path.clone(),
                    local_row,
                    text,
                });
            }
            cursor = content_end;
        }
        Err(EditorCoreError::NotFound(format!(
            "display row {display_row} exceeds MultiBuffer height {}",
            self.total_display_rows()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stitches_multiple_files_and_resolves_display_rows() -> Result<()> {
        let mut mb = MultiBuffer::new();
        mb.register_buffer("a.rs", RopeBuffer::from_text("a0\na1\na2\na3"));
        mb.register_buffer("b.rs", RopeBuffer::from_text("b0\nb1\nb2"));

        let ex_a = mb.push_excerpt("a.rs", 1, 2, 1)?;
        let _ex_b = mb.push_excerpt("b.rs", 0, 2, 0)?;

        assert_eq!(mb.total_display_rows(), 7);
        assert!(matches!(
            mb.resolve_display_row(0)?,
            MultiBufferRow::Header { excerpt_id, .. } if excerpt_id == ex_a
        ));
        assert!(matches!(
            mb.resolve_display_row(2)?,
            MultiBufferRow::Content { local_row: 1, text, .. } if text == "a1"
        ));
        assert!(matches!(
            mb.resolve_display_row(5)?,
            MultiBufferRow::Content { path, local_row: 0, text, .. } if path == "b.rs" && text == "b0"
        ));
        Ok(())
    }
}
