//! Module `editor_core::layout_map::display_map`.
//!
//! Domain responsibility: unified coordinate translator composing fold-hidden
//! line ranges, tab expansion, and soft-wrap width into viewport display rows.

use crate::error::{EditorCoreError, Result};
use crate::layout_map::tab_map::{TabConfig, TabMap};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Zero-based coordinate in logical un-wrapped buffer space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct BufferPoint {
    pub line: usize,
    pub char_col: usize,
}

/// Zero-based coordinate in wrapped, fold-collapsed display space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DisplayPoint {
    pub row: usize,
    pub col: usize,
}

/// Folded line range hiding lines `(header_line + 1)..=end_line_inclusive`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoldedBlock {
    pub header_line: usize,
    pub end_line_inclusive: usize,
}

/// Single rendered visual row emitted by [`DisplayMap`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplayRowSlice {
    pub display_row: usize,
    pub buffer_line: usize,
    pub start_char: usize,
    pub end_char: usize,
    pub is_continuation: bool,
    pub fold_summary: Option<usize>,
}

/// Composed viewport coordinate map over buffer lines, folds, tabs, and soft-wrap.
#[derive(Debug, Clone)]
pub struct DisplayMap {
    tab_map: TabMap,
    wrap_columns: usize,
    rows: Vec<DisplayRowSlice>,
    total_buffer_lines: usize,
}

impl DisplayMap {
    /// Builds a display projection for `lines`, optional `folds`, `tab_size`, and `wrap_columns`.
    pub fn build(
        lines: &[&str],
        folds: &[FoldedBlock],
        tab_size: usize,
        wrap_columns: usize,
    ) -> Result<Self> {
        if wrap_columns == 0 {
            return Err(EditorCoreError::InvalidState(
                "display_map wrap_columns must be greater than zero".to_owned(),
            ));
        }
        let tab_map = TabMap::new(TabConfig {
            tab_size,
            insert_spaces: true,
        })?;

        let mut rows = Vec::with_capacity(lines.len());
        let mut line_idx = 0usize;

        while line_idx < lines.len() {
            let matching_fold = folds.iter().find(|f| {
                f.header_line == line_idx && f.end_line_inclusive > f.header_line
            });

            let fold_summary = matching_fold.map(|f| {
                f.end_line_inclusive
                    .min(lines.len().saturating_sub(1))
                    .saturating_sub(f.header_line)
            });

            let line = lines[line_idx];
            let chars: Vec<char> = line.chars().collect();
            if chars.is_empty() {
                rows.push(DisplayRowSlice {
                    display_row: rows.len(),
                    buffer_line: line_idx,
                    start_char: 0,
                    end_char: 0,
                    is_continuation: false,
                    fold_summary,
                });
            } else {
                let mut seg_start = 0usize;
                let mut visual = 0usize;
                for (c_idx, &ch) in chars.iter().enumerate() {
                    let w = if ch == '\t' {
                        tab_size - (visual % tab_size)
                    } else {
                        1
                    };
                    if visual + w > wrap_columns && c_idx > seg_start {
                        rows.push(DisplayRowSlice {
                            display_row: rows.len(),
                            buffer_line: line_idx,
                            start_char: seg_start,
                            end_char: c_idx,
                            is_continuation: seg_start > 0,
                            fold_summary: if seg_start == 0 { fold_summary } else { None },
                        });
                        seg_start = c_idx;
                        visual = 0;
                    }
                    visual += w;
                }
                rows.push(DisplayRowSlice {
                    display_row: rows.len(),
                    buffer_line: line_idx,
                    start_char: seg_start,
                    end_char: chars.len(),
                    is_continuation: seg_start > 0,
                    fold_summary: if seg_start == 0 { fold_summary } else { None },
                });
            }

            if let Some(fold) = matching_fold {
                line_idx = fold.end_line_inclusive.saturating_add(1);
            } else {
                line_idx += 1;
            }
        }

        debug!(
            target: "editor_core",
            buffer_lines = lines.len(),
            display_rows = rows.len(),
            wrap_columns,
            "built DisplayMap"
        );
        Ok(Self {
            tab_map,
            wrap_columns,
            rows,
            total_buffer_lines: lines.len(),
        })
    }

    /// Translates a [`BufferPoint`] into its clamped [`DisplayPoint`].
    #[must_use]
    pub fn buffer_to_display(&self, lines: &[&str], point: BufferPoint) -> DisplayPoint {
        if self.rows.is_empty() {
            return DisplayPoint { row: 0, col: 0 };
        }
        // Snap hidden folded lines onto the nearest preceding visible header row.
        let best_idx = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, r)| r.buffer_line <= point.line)
            .filter(|(_, r)| r.buffer_line < point.line || r.start_char <= point.char_col)
            .map(|(idx, _)| idx)
            .last()
            .unwrap_or(0);

        let slice = &self.rows[best_idx];
        if slice.buffer_line != point.line {
            return DisplayPoint {
                row: slice.display_row,
                col: 0,
            };
        }

        let segment_text: String = lines
            .get(slice.buffer_line)
            .map(|l| {
                l.chars()
                    .skip(slice.start_char)
                    .take(slice.end_char.saturating_sub(slice.start_char))
                    .collect()
            })
            .unwrap_or_default();
        let local_char = point.char_col.saturating_sub(slice.start_char);
        let visual_col = self
            .tab_map
            .char_to_visual_col(&segment_text, local_char)
            .min(self.wrap_columns);

        DisplayPoint {
            row: slice.display_row,
            col: visual_col,
        }
    }

    /// Translates a [`DisplayPoint`] back to its underlying [`BufferPoint`].
    #[must_use]
    pub fn display_to_buffer(&self, lines: &[&str], point: DisplayPoint) -> BufferPoint {
        let Some(slice) = self.rows.get(point.row) else {
            let last_line = self.total_buffer_lines.saturating_sub(1);
            let len = lines.get(last_line).map_or(0, |l| l.chars().count());
            return BufferPoint {
                line: last_line,
                char_col: len,
            };
        };

        let segment_text: String = lines
            .get(slice.buffer_line)
            .map(|l| {
                l.chars()
                    .skip(slice.start_char)
                    .take(slice.end_char.saturating_sub(slice.start_char))
                    .collect()
            })
            .unwrap_or_default();
        let local_char = self.tab_map.visual_to_char_col(&segment_text, point.col);
        BufferPoint {
            line: slice.buffer_line,
            char_col: slice.start_char.saturating_add(local_char),
        }
    }

    /// Returns a slice of display rows visible in viewport `[start_row..start_row + max_rows)`.
    #[must_use]
    pub fn viewport_rows(&self, start_row: usize, max_rows: usize) -> &[DisplayRowSlice] {
        if start_row >= self.rows.len() {
            return &[];
        }
        let end = start_row.saturating_add(max_rows).min(self.rows.len());
        &self.rows[start_row..end]
    }

    /// Total display rows after applying soft-wrapping and folds.
    #[must_use]
    pub fn len_rows(&self) -> usize {
        self.rows.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_wrapped_and_folded_lines_bidirectionally() -> Result<()> {
        let lines = [
            "fn demo() {",
            "\tlet value = 123456;",
            "    println!(\"{value}\");",
            "}",
        ];
        let folds = [FoldedBlock {
            header_line: 1,
            end_line_inclusive: 2,
        }];
        let map = DisplayMap::build(&lines, &folds, 4, 12)?;
        // Line 0 wraps into 1 row, line 1 wraps into 2 rows, line 2 hidden, line 3 is 1 row => 4 rows.
        assert_eq!(map.len_rows(), 4);

        let dp = map.buffer_to_display(&lines, BufferPoint { line: 1, char_col: 6 });
        assert_eq!(dp.row, 1);
        let back = map.display_to_buffer(&lines, dp);
        assert_eq!(back, BufferPoint { line: 1, char_col: 6 });

        // Folded line 2 snaps cleanly to header line 1.
        let snapped = map.buffer_to_display(&lines, BufferPoint { line: 2, char_col: 3 });
        assert_eq!(snapped.row, 2);
        Ok(())
    }

    #[test]
    fn rejects_zero_wrap_width() {
        assert!(DisplayMap::build(&["abc"], &[], 4, 0).is_err());
    }
}
