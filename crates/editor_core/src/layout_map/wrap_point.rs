//! Module `editor_core::layout_map::wrap_point`.
//!
//! Domain responsibility: soft-wrap visual column arithmetic, tab-stop visual
//! expansion, display-column-to-UTF-8 byte clamping, and vertical caret goal-column
//! movement across wrapped display segments.

use serde::{Deserialize, Serialize};

use crate::error::{EditorCoreError, Result};
use crate::layout_map::wrap_map::{BufferPoint, WrapPoint, WrappedSegment};

/// Visual cell width measurement result for a slice of source text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualWidthSpan {
    pub bytes: usize,
    pub display_columns: usize,
}

/// Computes visual column width of a single Unicode scalar given current `col` and `tab_width`.
#[must_use]
pub fn char_display_width(ch: char, current_col: usize, tab_width: usize) -> usize {
    if ch == '\t' {
        let tw = tab_width.max(1);
        tw - (current_col % tw)
    } else if ch.is_control() {
        0
    } else {
        1
    }
}

/// Expands logical byte offset `byte_col` within `line` into visual display columns.
pub fn byte_col_to_visual_col(line: &str, byte_col: usize, tab_width: usize) -> Result<usize> {
    if tab_width == 0 {
        return Err(EditorCoreError::InvalidState(
            "tab_width must be greater than zero".to_owned(),
        ));
    }
    let clamped = byte_col.min(line.len());
    let mut visual_col = 0usize;
    for (idx, ch) in line.char_indices() {
        if idx >= clamped {
            break;
        }
        visual_col = visual_col.saturating_add(char_display_width(ch, visual_col, tab_width));
    }
    Ok(visual_col)
}

/// Converts a desired visual column inside `segment` on `line` into a valid UTF-8 byte offset.
#[must_use]
pub fn visual_col_to_byte_offset(
    line: &str,
    segment: &WrappedSegment,
    target_visual_col: usize,
    tab_width: usize,
) -> usize {
    let start = segment.start_byte.min(line.len());
    let end = segment.end_byte.min(line.len());
    if start >= end || !line.is_char_boundary(start) || !line.is_char_boundary(end) {
        return start;
    }

    let slice = &line[start..end];
    let mut visual_col = 0usize;
    for (rel_idx, ch) in slice.char_indices() {
        let w = char_display_width(ch, visual_col, tab_width);
        if visual_col.saturating_add(w) > target_visual_col {
            return start.saturating_add(rel_idx);
        }
        visual_col = visual_col.saturating_add(w);
    }
    end
}

/// Maps a [`WrapPoint`] onto a [`BufferPoint`] given the full `segments` table and `lines`.
#[must_use]
pub fn resolve_wrap_point_to_buffer(
    segments: &[WrappedSegment],
    lines: &[&str],
    point: WrapPoint,
    tab_width: usize,
) -> Option<BufferPoint> {
    let seg = segments.get(point.display_row)?;
    let line = lines.get(seg.buffer_row).copied().unwrap_or("");
    let col = visual_col_to_byte_offset(line, seg, point.display_col, tab_width.max(1));
    Some(BufferPoint {
        row: seg.buffer_row,
        col,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_tabs_between_byte_and_visual_columns() -> Result<()> {
        let line = "\tlet x = 1;";
        // Leading tab at col 0 with tab_width=4 spans 4 display cols.
        assert_eq!(byte_col_to_visual_col(line, 1, 4)?, 4);
        assert_eq!(byte_col_to_visual_col(line, 4, 4)?, 7);

        let seg = WrappedSegment {
            buffer_row: 0,
            start_byte: 0,
            end_byte: line.len(),
            display_width: 14,
            is_continuation: false,
        };
        let resolved = resolve_wrap_point_to_buffer(
            &[seg],
            &[line],
            WrapPoint {
                display_row: 0,
                display_col: 7,
            },
            4,
        );
        assert_eq!(resolved, Some(BufferPoint { row: 0, col: 4 }));
        Ok(())
    }
}
