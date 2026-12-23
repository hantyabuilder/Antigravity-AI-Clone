//! Module `editor_core::folding::fold_range`.
//!
//! Domain responsibility: validated line-based code-folding range algebra
//! supporting nesting checks, collapse toggles, and deterministic line-edit
//! range shifting.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};

/// Origin that produced a foldable region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FoldKind {
    Region,
    Comment,
    Imports,
    SyntaxBlock,
    Indent,
}

/// Validated zero-based inclusive fold span `[start_line, end_line]` where `end_line > start_line`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoldRange {
    pub start_line: usize,
    pub end_line: usize,
    pub kind: FoldKind,
    pub collapsed: bool,
    pub placeholder: String,
}

impl FoldRange {
    /// Creates a validated fold range spanning at least two lines.
    pub fn new(
        start_line: usize,
        end_line: usize,
        kind: FoldKind,
        placeholder: impl Into<String>,
    ) -> Result<Self> {
        if end_line <= start_line {
            return Err(EditorCoreError::InvalidState(format!(
                "fold range must span >= 2 lines (got {start_line}..={end_line})"
            )));
        }
        Ok(Self {
            start_line,
            end_line,
            kind,
            collapsed: false,
            placeholder: placeholder.into(),
        })
    }

    /// Number of body lines hidden when this fold is collapsed.
    #[must_use]
    pub fn hidden_line_count(&self) -> usize {
        self.end_line.saturating_sub(self.start_line)
    }

    /// Returns true if `line` lies strictly inside the hidden interior `(start_line, end_line]`.
    #[must_use]
    pub fn hides_line(&self, line: usize) -> bool {
        self.collapsed && line > self.start_line && line <= self.end_line
    }

    /// Returns true if `self` strictly or identically encloses `other`.
    #[must_use]
    pub fn contains(&self, other: &Self) -> bool {
        self.start_line <= other.start_line && self.end_line >= other.end_line
    }

    /// Returns true if two ranges partially overlap without proper nesting.
    #[must_use]
    pub fn conflicts_with(&self, other: &Self) -> bool {
        if self.end_line < other.start_line || other.end_line < self.start_line {
            return false;
        }
        !(self.contains(other) || other.contains(self))
    }

    /// Toggles collapsed state and returns the new state.
    pub fn toggle(&mut self) -> bool {
        self.collapsed = !self.collapsed;
        self.collapsed
    }

    /// Shifts this fold range after a line edit replacing `edit_start` for `old_span`
    /// lines with `new_span` lines. Returns `None` if the edit invalidated the fold.
    #[must_use]
    pub fn shift_for_line_edit(&self, edit_start: usize, old_span: usize, new_span: usize) -> Option<Self> {
        let edit_end = edit_start.saturating_add(old_span);
        let delta = (new_span as isize) - (old_span as isize);

        // Edit completely below the fold.
        if edit_start > self.end_line {
            return Some(self.clone());
        }
        // Edit completely above the fold.
        if edit_end <= self.start_line {
            let next_start = ((self.start_line as isize) + delta).max(0) as usize;
            let next_end = ((self.end_line as isize) + delta).max(0) as usize;
            if next_end <= next_start {
                return None;
            }
            return Some(Self {
                start_line: next_start,
                end_line: next_end,
                ..self.clone()
            });
        }
        // Edit overlaps the fold header line — invalidate.
        if edit_start <= self.start_line && edit_end > self.start_line {
            return None;
        }
        // Edit strictly inside the fold body.
        let next_end = ((self.end_line as isize) + delta).max(0) as usize;
        if next_end <= self.start_line {
            return None;
        }
        Some(Self {
            end_line: next_end,
            ..self.clone()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_nesting_and_conflicts() -> Result<()> {
        let outer = FoldRange::new(0, 10, FoldKind::SyntaxBlock, "...")?;
        let inner = FoldRange::new(2, 6, FoldKind::Indent, "...")?;
        let bad = FoldRange::new(5, 12, FoldKind::Indent, "...")?;
        assert!(outer.contains(&inner));
        assert!(!outer.conflicts_with(&inner));
        assert!(outer.conflicts_with(&bad));
        Ok(())
    }

    #[test]
    fn shifts_or_invalidates_on_line_edits() -> Result<()> {
        let mut r = FoldRange::new(5, 12, FoldKind::SyntaxBlock, "...")?;
        assert!(r.toggle());
        assert!(r.hides_line(6));
        assert!(!r.hides_line(5));

        let shifted_down = r.shift_for_line_edit(0, 1, 4);
        assert_eq!(shifted_down.map(|f| (f.start_line, f.end_line)), Some((8, 15)));

        let grown = r.shift_for_line_edit(7, 1, 3);
        assert_eq!(grown.map(|f| (f.start_line, f.end_line)), Some((5, 14)));

        let invalidated = r.shift_for_line_edit(4, 3, 1);
        assert!(invalidated.is_none());
        Ok(())
    }
}
