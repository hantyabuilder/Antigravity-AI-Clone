//! Module `editor_core::multibuffer::excerpt`.
//!
//! Domain responsibility: source-buffer excerpt spans, adjacent/overlapping
//! excerpt coalescing, line-edit shifting, and local-row coordinate mapping.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Inclusive-start / exclusive-end line range belonging to a source file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExcerptSpec {
    pub id: u64,
    pub path: String,
    pub start_line: usize,
    pub end_line_exclusive: usize,
    pub total_buffer_lines: usize,
}

impl ExcerptSpec {
    /// Constructs a validated excerpt clamped within `total_buffer_lines`.
    pub fn new(
        id: u64,
        path: impl Into<String>,
        start_line: usize,
        end_line_exclusive: usize,
        context_lines: usize,
        total_buffer_lines: usize,
    ) -> Result<Self> {
        let path = path.into();
        if path.trim().is_empty() {
            return Err(EditorCoreError::InvalidState(
                "excerpt path cannot be empty".to_owned(),
            ));
        }
        if total_buffer_lines == 0 {
            return Err(EditorCoreError::InvalidState(
                "cannot create excerpt for an empty buffer".to_owned(),
            ));
        }
        if start_line >= end_line_exclusive || end_line_exclusive > total_buffer_lines {
            return Err(EditorCoreError::InvalidState(format!(
                "excerpt range [{start_line}..{end_line_exclusive}) out of bounds for {total_buffer_lines} lines"
            )));
        }
        let clamped_start = start_line.saturating_sub(context_lines);
        let clamped_end = end_line_exclusive
            .saturating_add(context_lines)
            .min(total_buffer_lines);

        Ok(Self {
            id,
            path,
            start_line: clamped_start,
            end_line_exclusive: clamped_end,
            total_buffer_lines,
        })
    }

    /// Number of visible content lines inside this excerpt.
    #[must_use]
    pub fn len_lines(&self) -> usize {
        self.end_line_exclusive.saturating_sub(self.start_line)
    }

    /// Maps an excerpt-relative row (`0..len_lines()`) back to its buffer line.
    #[must_use]
    pub fn to_buffer_line(&self, excerpt_row: usize) -> Option<usize> {
        if excerpt_row < self.len_lines() {
            Some(self.start_line.saturating_add(excerpt_row))
        } else {
            None
        }
    }

    /// Maps a buffer line into an excerpt-relative row if contained.
    #[must_use]
    pub fn to_excerpt_row(&self, buffer_line: usize) -> Option<usize> {
        if buffer_line >= self.start_line && buffer_line < self.end_line_exclusive {
            Some(buffer_line - self.start_line)
        } else {
            None
        }
    }

    /// Returns `true` when two excerpts on the same file overlap or touch within `gap_lines`.
    #[must_use]
    pub fn overlaps_or_adjacent(&self, other: &Self, gap_lines: usize) -> bool {
        if self.path != other.path {
            return false;
        }
        let self_end = self.end_line_exclusive.saturating_add(gap_lines);
        let other_end = other.end_line_exclusive.saturating_add(gap_lines);
        self.start_line <= other_end && other.start_line <= self_end
    }

    /// Updates excerpt boundaries when `old_lines` are replaced by `new_lines` at `at_line`.
    pub fn apply_line_edit(&mut self, at_line: usize, old_lines: usize, new_lines: usize) {
        let delta_add = new_lines.saturating_sub(old_lines);
        let delta_sub = old_lines.saturating_sub(new_lines);

        self.total_buffer_lines = self
            .total_buffer_lines
            .saturating_add(delta_add)
            .saturating_sub(delta_sub)
            .max(1);

        if at_line < self.start_line {
            let edit_end = at_line.saturating_add(old_lines);
            if edit_end <= self.start_line {
                self.start_line = self
                    .start_line
                    .saturating_add(delta_add)
                    .saturating_sub(delta_sub);
                self.end_line_exclusive = self
                    .end_line_exclusive
                    .saturating_add(delta_add)
                    .saturating_sub(delta_sub);
            } else {
                self.start_line = at_line;
                self.end_line_exclusive = self
                    .end_line_exclusive
                    .saturating_add(delta_add)
                    .saturating_sub(delta_sub)
                    .max(self.start_line.saturating_add(1));
            }
        } else if at_line < self.end_line_exclusive {
            self.end_line_exclusive = self
                .end_line_exclusive
                .saturating_add(delta_add)
                .saturating_sub(delta_sub)
                .max(self.start_line.saturating_add(1));
        }

        self.end_line_exclusive = self.end_line_exclusive.min(self.total_buffer_lines);
        self.start_line = self
            .start_line
            .min(self.end_line_exclusive.saturating_sub(1));
    }
}

/// Coalesces overlapping or nearby excerpts belonging to the same source file.
#[must_use]
pub fn coalesce_excerpts(mut specs: Vec<ExcerptSpec>, merge_gap_lines: usize) -> Vec<ExcerptSpec> {
    if specs.len() <= 1 {
        return specs;
    }

    specs.sort_by(|a, b| {
        a.path
            .cmp(&b.path)
            .then_with(|| a.start_line.cmp(&b.start_line))
            .then_with(|| a.end_line_exclusive.cmp(&b.end_line_exclusive))
    });

    let mut merged: Vec<ExcerptSpec> = Vec::with_capacity(specs.len());
    for item in specs {
        if let Some(last) = merged.last_mut() {
            if last.overlaps_or_adjacent(&item, merge_gap_lines) {
                last.end_line_exclusive = last.end_line_exclusive.max(item.end_line_exclusive);
                last.total_buffer_lines = last.total_buffer_lines.max(item.total_buffer_lines);
                continue;
            }
        }
        merged.push(item);
    }

    debug!(
        target: "editor_core",
        result_count = merged.len(),
        merge_gap_lines,
        "coalesced multibuffer excerpts"
    );
    merged
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_overlapping_same_file_excerpts_and_preserves_other_files() -> Result<()> {
        let e1 = ExcerptSpec::new(1, "src/lib.rs", 10, 15, 2, 100)?;
        let e2 = ExcerptSpec::new(2, "src/lib.rs", 18, 22, 2, 100)?;
        let e3 = ExcerptSpec::new(3, "src/main.rs", 1, 5, 0, 40)?;

        let coalesced = coalesce_excerpts(vec![e2, e3, e1], 1);
        assert_eq!(coalesced.len(), 2);
        assert_eq!(coalesced[0].path, "src/lib.rs");
        assert_eq!(coalesced[0].start_line, 8);
        assert_eq!(coalesced[0].end_line_exclusive, 24);
        assert_eq!(coalesced[0].to_buffer_line(2), Some(10));
        Ok(())
    }

    #[test]
    fn shifts_excerpt_when_lines_inserted_above_and_inside() -> Result<()> {
        let mut ex = ExcerptSpec::new(10, "src/rope.rs", 20, 30, 0, 50)?;
        ex.apply_line_edit(5, 0, 3);
        assert_eq!((ex.start_line, ex.end_line_exclusive), (23, 33));

        ex.apply_line_edit(25, 1, 4);
        assert_eq!((ex.start_line, ex.end_line_exclusive), (23, 36));
        Ok(())
    }
}
