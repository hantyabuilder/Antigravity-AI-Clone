//! Module `editor_core::cursor::column_memory`.
//!
//! Domain responsibility: multi-caret sticky visual column tracking across
//! vertical navigation, tab-aware display column translation, and automatic
//! reset upon horizontal motions or buffer edits.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{EditorCoreError, Result};

/// Sticky horizontal column target preserved during vertical cursor moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColumnAffinity {
    /// Target visual display column (accounting for tab expansion).
    VisualCol(usize),
    /// Pinned to the end of every visited line (activated by `End` key).
    EndOfLinePinned,
}

impl Default for ColumnAffinity {
    fn default() -> Self {
        Self::VisualCol(0)
    }
}

/// Converts a 0-based character column on `line` into its expanded visual column.
#[must_use]
pub fn char_col_to_visual_col(line: &str, char_col: usize, tab_width: usize) -> usize {
    let tab = tab_width.max(1);
    let mut visual = 0usize;
    for (idx, ch) in line.chars().enumerate() {
        if idx >= char_col {
            break;
        }
        if ch == '\t' {
            let step = tab - (visual % tab);
            visual = visual.saturating_add(step);
        } else {
            visual = visual.saturating_add(1);
        }
    }
    visual
}

/// Maps a target visual column back to the closest 0-based character column on `line`.
#[must_use]
pub fn visual_col_to_char_col(line: &str, target_visual_col: usize, tab_width: usize) -> usize {
    let tab = tab_width.max(1);
    let mut visual = 0usize;
    let mut char_idx = 0usize;
    for ch in line.chars() {
        if visual >= target_visual_col {
            break;
        }
        let width = if ch == '\t' {
            tab - (visual % tab)
        } else {
            1
        };
        if visual.saturating_add(width) > target_visual_col {
            // Snap left if target falls inside a wide tab stop closer to start.
            let dist_left = target_visual_col.saturating_sub(visual);
            let dist_right = visual.saturating_add(width).saturating_sub(target_visual_col);
            if dist_left < dist_right {
                return char_idx;
            }
            return char_idx.saturating_add(1);
        }
        visual = visual.saturating_add(width);
        char_idx = char_idx.saturating_add(1);
    }
    char_idx
}

/// Resolves the destination character column on `target_line` for an existing [`ColumnAffinity`].
#[must_use]
pub fn resolve_target_char_col(
    target_line: &str,
    affinity: ColumnAffinity,
    tab_width: usize,
) -> usize {
    match affinity {
        ColumnAffinity::EndOfLinePinned => target_line.chars().count(),
        ColumnAffinity::VisualCol(vcol) => visual_col_to_char_col(target_line, vcol, tab_width),
    }
}

/// Per-caret sticky column tracker maintained across editor cursor movements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CursorColumnMemory {
    tab_width: usize,
    affinities: BTreeMap<u64, ColumnAffinity>,
}

impl Default for CursorColumnMemory {
    fn default() -> Self {
        Self {
            tab_width: 4,
            affinities: BTreeMap::new(),
        }
    }
}

impl CursorColumnMemory {
    /// Constructs a column memory table with a validated positive tab width.
    pub fn new(tab_width: usize) -> Result<Self> {
        if tab_width == 0 || tab_width > 16 {
            return Err(EditorCoreError::InvalidState(
                "tab_width for column memory must be within 1..=16".to_owned(),
            ));
        }
        Ok(Self {
            tab_width,
            affinities: BTreeMap::new(),
        })
    }

    /// Records a horizontal or edit placement, resetting sticky visual column.
    pub fn record_horizontal(&mut self, caret_id: u64, line_text: &str, char_col: usize) {
        let visual = char_col_to_visual_col(line_text, char_col, self.tab_width);
        self.affinities
            .insert(caret_id, ColumnAffinity::VisualCol(visual));
    }

    /// Pins `caret_id` to end-of-line affinity until a horizontal reset occurs.
    pub fn pin_end_of_line(&mut self, caret_id: u64) {
        self.affinities
            .insert(caret_id, ColumnAffinity::EndOfLinePinned);
    }

    /// Computes destination character column on `next_line_text` while keeping sticky affinity.
    #[must_use]
    pub fn step_vertical(&mut self, caret_id: u64, current_line: &str, current_char_col: usize, next_line: &str) -> usize {
        let affinity = *self.affinities.entry(caret_id).or_insert_with(|| {
            ColumnAffinity::VisualCol(char_col_to_visual_col(
                current_line,
                current_char_col,
                self.tab_width,
            ))
        });
        resolve_target_char_col(next_line, affinity, self.tab_width)
    }

    /// Returns stored affinity for `caret_id`, if tracked.
    #[must_use]
    pub fn get(&self, caret_id: u64) -> Option<ColumnAffinity> {
        self.affinities.get(&caret_id).copied()
    }

    /// Removes stale caret entries after cursor merging or deletion.
    pub fn remove_caret(&mut self, caret_id: u64) {
        self.affinities.remove(&caret_id);
    }

    /// Clears all remembered column affinities (for example on document reload).
    pub fn clear(&mut self) {
        self.affinities.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_between_char_and_tab_expanded_visual_columns() {
        let line = "\tlet x = \"🦀\";";
        assert_eq!(char_col_to_visual_col(line, 1, 4), 4);
        assert_eq!(char_col_to_visual_col(line, 5, 4), 8);
        assert_eq!(visual_col_to_char_col(line, 4, 4), 1);
        assert_eq!(visual_col_to_char_col(line, 8, 4), 5);
    }

    #[test]
    fn preserves_preferred_column_across_short_lines() -> Result<()> {
        let mut mem = CursorColumnMemory::new(4)?;
        let long_line = "pub fn apply_edits_safely(snapshot: &Rope) -> Result<()> {";
        let blank_line = "";
        let next_long = "    let count = snapshot.byte_len().saturating_add(1);";

        mem.record_horizontal(1, long_line, 24);
        let col_on_blank = mem.step_vertical(1, long_line, 24, blank_line);
        assert_eq!(col_on_blank, 0);

        let col_on_next = mem.step_vertical(1, blank_line, col_on_blank, next_long);
        assert_eq!(col_on_next, 24);

        mem.pin_end_of_line(2);
        assert_eq!(mem.step_vertical(2, blank_line, 0, next_long), next_long.chars().count());
        assert!(CursorColumnMemory::new(0).is_err());
        Ok(())
    }
}
