//! Editor gutter model combining line numbers, git markers, breakpoints, diagnostics, and folds.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::diagnostics::diagnostic_set::DiagnosticSeverity;

/// Line-numbering presentation mode configured in the editor gutter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LineNumberMode {
    Absolute,
    Relative,
    /// Shows absolute number on the active caret row and relative distances elsewhere.
    Hybrid,
    Hidden,
}

/// Git working-copy diff decoration painted in the gutter bar column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GitGutterMark {
    Added,
    Modified,
    DeletedAbove,
}

/// Fold chevron glyph rendered next to foldable headers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FoldGlyph {
    None,
    Expanded,
    Collapsed,
}

/// Clickable gutter lane identified during pointer hit-testing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum GutterLane {
    Breakpoint,
    LineNumber,
    Diagnostic,
    FoldChevron,
    GitBar,
}

/// Computed render data for one visible editor row inside the gutter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GutterRowModel {
    pub buffer_line: usize,
    pub label: String,
    pub is_active_line: bool,
    pub has_breakpoint: bool,
    pub git_mark: Option<GitGutterMark>,
    pub diagnostic: Option<DiagnosticSeverity>,
    pub fold_glyph: FoldGlyph,
}

/// Column widths computed for crisp monospace gutter layout alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GutterMetrics {
    pub line_number_digits: usize,
    pub total_columns: usize,
}

/// Stateful gutter model backing hit-testing and frame-ready row snapshots.
#[derive(Debug, Clone)]
pub struct GutterModel {
    mode: LineNumberMode,
    total_lines: usize,
    active_line: usize,
    breakpoints: BTreeSet<usize>,
    git_marks: BTreeMap<usize, GitGutterMark>,
    diagnostics: BTreeMap<usize, DiagnosticSeverity>,
    folds: BTreeMap<usize, FoldGlyph>,
}

impl Default for GutterModel {
    fn default() -> Self {
        Self {
            mode: LineNumberMode::Absolute,
            total_lines: 1,
            active_line: 0,
            breakpoints: BTreeSet::new(),
            git_marks: BTreeMap::new(),
            diagnostics: BTreeMap::new(),
            folds: BTreeMap::new(),
        }
    }
}

impl GutterModel {
    /// Creates a new [`GutterModel`] initialized for `total_lines` rows.
    #[must_use]
    pub fn new(mode: LineNumberMode, total_lines: usize) -> Self {
        Self {
            mode,
            total_lines: total_lines.max(1),
            ..Self::default()
        }
    }

    /// Updates line-number rendering style.
    pub fn set_mode(&mut self, mode: LineNumberMode) {
        self.mode = mode;
    }

    /// Updates total line count and active 0-based cursor row.
    pub fn set_cursor_context(&mut self, total_lines: usize, active_line: usize) {
        self.total_lines = total_lines.max(1);
        self.active_line = active_line.min(self.total_lines.saturating_sub(1));
    }

    /// Toggles a debugger breakpoint on a 0-based buffer line, returning the new state.
    pub fn toggle_breakpoint(&mut self, line: usize) -> bool {
        let added = if self.breakpoints.contains(&line) {
            self.breakpoints.remove(&line);
            false
        } else {
            self.breakpoints.insert(line);
            true
        };
        debug!(target: "editor_core", line, added, "toggled gutter breakpoint");
        added
    }

    /// Sets or clears git diff markers for the buffer.
    pub fn set_git_marks(&mut self, marks: BTreeMap<usize, GitGutterMark>) {
        self.git_marks = marks;
    }

    /// Sets per-line worst diagnostic severity badges.
    pub fn set_diagnostics(&mut self, diagnostics: BTreeMap<usize, DiagnosticSeverity>) {
        self.diagnostics = diagnostics;
    }

    /// Sets per-line fold chevron glyphs.
    pub fn set_folds(&mut self, folds: BTreeMap<usize, FoldGlyph>) {
        self.folds = folds;
    }

    /// Computes aligned column widths for the current total line count and mode.
    #[must_use]
    pub fn metrics(&self) -> GutterMetrics {
        let line_number_digits = if self.mode == LineNumberMode::Hidden {
            0
        } else {
            count_digits(self.total_lines).max(3)
        };
        // Breakpoint (1) + diagnostic (1) + digits + fold (1) + git bar (1) + padding (1)
        let total_columns = 4usize
            .saturating_add(line_number_digits)
            .saturating_add(usize::from(line_number_digits > 0));
        GutterMetrics {
            line_number_digits,
            total_columns,
        }
    }

    /// Produces a render model for a single 0-based `buffer_line`.
    #[must_use]
    pub fn build_row(&self, buffer_line: usize) -> GutterRowModel {
        let is_active_line = buffer_line == self.active_line;
        let label = match self.mode {
            LineNumberMode::Hidden => String::new(),
            LineNumberMode::Absolute => (buffer_line.saturating_add(1)).to_string(),
            LineNumberMode::Relative => buffer_line.abs_diff(self.active_line).to_string(),
            LineNumberMode::Hybrid => {
                if is_active_line {
                    (buffer_line.saturating_add(1)).to_string()
                } else {
                    buffer_line.abs_diff(self.active_line).to_string()
                }
            }
        };

        GutterRowModel {
            buffer_line,
            label,
            is_active_line,
            has_breakpoint: self.breakpoints.contains(&buffer_line),
            git_mark: self.git_marks.get(&buffer_line).copied(),
            diagnostic: self.diagnostics.get(&buffer_line).copied(),
            fold_glyph: self.folds.get(&buffer_line).copied().unwrap_or(FoldGlyph::None),
        }
    }

    /// Maps a 0-based gutter character column to its clickable [`GutterLane`].
    #[must_use]
    pub fn hit_test_column(&self, column: usize) -> Option<GutterLane> {
        let m = self.metrics();
        if column >= m.total_columns {
            return None;
        }
        if column == 0 {
            return Some(GutterLane::Breakpoint);
        }
        if column == 1 {
            return Some(GutterLane::Diagnostic);
        }
        let num_end = 2usize.saturating_add(m.line_number_digits);
        if column < num_end {
            return Some(GutterLane::LineNumber);
        }
        if m.line_number_digits > 0 && column == num_end {
            return Some(GutterLane::LineNumber);
        }
        let fold_col = num_end.saturating_add(usize::from(m.line_number_digits > 0));
        if column == fold_col {
            return Some(GutterLane::FoldChevron);
        }
        Some(GutterLane::GitBar)
    }
}

fn count_digits(mut n: usize) -> usize {
    if n == 0 {
        return 1;
    }
    let mut digits = 0usize;
    while n > 0 {
        digits += 1;
        n /= 10;
    }
    digits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_hybrid_line_numbers_and_hit_tests_lanes() {
        let mut model = GutterModel::new(LineNumberMode::Hybrid, 1200);
        model.set_cursor_context(1200, 9);
        assert!(model.toggle_breakpoint(9));
        let active = model.build_row(9);
        assert_eq!(active.label, "10");
        assert!(active.is_active_line);
        assert!(active.has_breakpoint);
        assert_eq!(model.build_row(6).label, "3");
        assert_eq!(model.metrics().line_number_digits, 4);
        assert_eq!(model.hit_test_column(0), Some(GutterLane::Breakpoint));
        assert_eq!(model.hit_test_column(1), Some(GutterLane::Diagnostic));
        assert_eq!(model.hit_test_column(3), Some(GutterLane::LineNumber));
    }
}
