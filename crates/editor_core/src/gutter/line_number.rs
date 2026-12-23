//! Module `editor_core::gutter::line_number`.
//!
//! Domain responsibility: line-number column width calculation, Absolute /
//! Relative / Hybrid row label formatting, wrapped-line suppression, and
//! pixel hit-testing helpers for the editor gutter.

use crate::error::{EditorCoreError, Result};
use crate::gutter::gutter_model::LineNumberMode;
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Layout metrics computed for crisp right-aligned monospace gutter rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineNumberLayout {
    pub digits: usize,
    pub total_lines: usize,
    pub padding_left_cols: usize,
    pub padding_right_cols: usize,
}

impl LineNumberLayout {
    /// Computes gutter column metrics ensuring a minimum digit column width.
    #[must_use]
    pub fn compute(total_lines: usize, min_digits: usize) -> Self {
        let effective = total_lines.max(1);
        let digits = digit_count(effective).max(min_digits.max(1));
        Self {
            digits,
            total_lines: effective,
            padding_left_cols: 1,
            padding_right_cols: 1,
        }
    }

    /// Total monospace columns consumed by the line-number lane.
    #[must_use]
    pub fn lane_columns(&self, mode: LineNumberMode) -> usize {
        if mode == LineNumberMode::Hidden {
            return 0;
        }
        self.padding_left_cols
            .saturating_add(self.digits)
            .saturating_add(self.padding_right_cols)
    }
}

/// Pure formatter converting `(buffer_line, active_line, is_soft_wrapped_cont)` into strings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineNumberFormatter {
    mode: LineNumberMode,
    layout: LineNumberLayout,
}

impl LineNumberFormatter {
    /// Builds a formatter for `mode` and `total_lines`.
    #[must_use]
    pub fn new(mode: LineNumberMode, total_lines: usize, min_digits: usize) -> Self {
        let layout = LineNumberLayout::compute(total_lines, min_digits);
        debug!(
            target: "editor_core",
            ?mode,
            total_lines,
            digits = layout.digits,
            "configured LineNumberFormatter"
        );
        Self { mode, layout }
    }

    /// Formats a right-aligned line label for `buffer_line` (0-based).
    /// Soft-wrapped continuation sub-lines receive blank padding of matching width.
    #[must_use]
    pub fn format_row(
        &self,
        buffer_line: usize,
        active_line: usize,
        is_wrapped_continuation: bool,
    ) -> String {
        if self.mode == LineNumberMode::Hidden {
            return String::new();
        }
        let width = self.layout.digits;
        if is_wrapped_continuation {
            return " ".repeat(width);
        }

        let numeric_label = match self.mode {
            LineNumberMode::Absolute => buffer_line.saturating_add(1),
            LineNumberMode::Relative => buffer_line.abs_diff(active_line),
            LineNumberMode::Hybrid => {
                if buffer_line == active_line {
                    buffer_line.saturating_add(1)
                } else {
                    buffer_line.abs_diff(active_line)
                }
            }
            LineNumberMode::Hidden => return String::new(),
        };

        format!("{numeric_label:>width$}")
    }

    /// Resolves a vertical pixel coordinate inside a viewport into a 0-based visible row index.
    pub fn hit_test_visual_row(y_px: f32, scroll_top_px: f32, line_height_px: f32) -> Result<usize> {
        if !line_height_px.is_finite() || line_height_px <= 0.0 {
            return Err(EditorCoreError::InvalidState(
                "line_height_px must be finite and greater than zero".to_owned(),
            ));
        }
        if !y_px.is_finite() || y_px < 0.0 || !scroll_top_px.is_finite() || scroll_top_px < 0.0 {
            return Err(EditorCoreError::InvalidState(
                "viewport y_px and scroll_top_px must be non-negative finite floats".to_owned(),
            ));
        }
        let abs_y = y_px + scroll_top_px;
        Ok((abs_y / line_height_px).floor() as usize)
    }

    /// Returns computed layout dimensions.
    #[must_use]
    pub fn layout(&self) -> LineNumberLayout {
        self.layout
    }
}

/// Counts base-10 digits required to format a 1-based line number `n`.
#[must_use]
pub fn digit_count(mut n: usize) -> usize {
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
    fn formats_hybrid_absolute_and_wrapped_continuations() {
        let fmt = LineNumberFormatter::new(LineNumberMode::Hybrid, 120, 2);
        assert_eq!(fmt.layout().digits, 3);
        assert_eq!(fmt.format_row(9, 9, false), " 10");
        assert_eq!(fmt.format_row(7, 9, false), "  2");
        assert_eq!(fmt.format_row(9, 9, true), "   ");

        let hidden = LineNumberFormatter::new(LineNumberMode::Hidden, 120, 2);
        assert_eq!(hidden.layout().lane_columns(LineNumberMode::Hidden), 0);
        assert_eq!(hidden.format_row(0, 0, false), "");
    }

    #[test]
    fn hit_tests_visual_rows_and_rejects_invalid_heights() -> Result<()> {
        assert_eq!(LineNumberFormatter::hit_test_visual_row(45.0, 20.0, 20.0)?, 3);
        assert!(LineNumberFormatter::hit_test_visual_row(10.0, 0.0, 0.0).is_err());
        Ok(())
    }
}
