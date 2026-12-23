//! Soft-wrap layout map translating buffer coordinates into wrapped display rows.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{EditorCoreError, Result};

/// Configuration governing soft-wrapping and tab-stop expansion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WrapConfig {
    pub enabled: bool,
    /// Maximum visual columns allowed per wrapped display row.
    pub wrap_column: usize,
    /// Tab stop width measured in space columns.
    pub tab_width: usize,
}

impl Default for WrapConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            wrap_column: 100,
            tab_width: 4,
        }
    }
}

/// 0-based coordinate in logical buffer space (`col` is a UTF-8 byte offset within `row`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BufferPoint {
    pub row: usize,
    pub col: usize,
}

/// 0-based coordinate in wrapped visual display space.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WrapPoint {
    pub display_row: usize,
    pub display_col: usize,
}

/// Single visual segment produced by wrapping one logical buffer line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WrappedSegment {
    pub buffer_row: usize,
    /// Inclusive UTF-8 byte start within the logical buffer line.
    pub start_byte: usize,
    /// Exclusive UTF-8 byte end within the logical buffer line.
    pub end_byte: usize,
    /// Expanded visual column width of this segment.
    pub display_width: usize,
    pub is_continuation: bool,
}

/// Maintains wrapped visual segments for all lines in a buffer with coordinate conversion.
#[derive(Debug, Clone)]
pub struct WrapMap {
    config: WrapConfig,
    segments: Vec<WrappedSegment>,
    /// Index into `segments` for the first segment of each buffer row.
    row_offsets: Vec<usize>,
}

impl WrapMap {
    /// Validates configuration and builds an empty [`WrapMap`].
    pub fn new(config: WrapConfig) -> Result<Self> {
        if config.wrap_column == 0 || config.tab_width == 0 {
            return Err(EditorCoreError::InvalidState(
                "wrap_column and tab_width must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            config,
            segments: Vec::new(),
            row_offsets: Vec::new(),
        })
    }

    /// Recomputes wrapped segments from an iterator of logical buffer lines.
    pub fn rebuild<'a, I>(&mut self, lines: I)
    where
        I: IntoIterator<Item = &'a str>,
    {
        self.segments.clear();
        self.row_offsets.clear();

        for (row, line) in lines.into_iter().enumerate() {
            self.row_offsets.push(self.segments.len());
            self.wrap_single_line(row, line);
        }

        debug!(
            target: "editor_core",
            logical_rows = self.row_offsets.len(),
            display_rows = self.segments.len(),
            "rebuilt soft-wrap map"
        );
    }

    /// Total number of visual display rows produced by wrapping.
    #[must_use]
    pub fn display_row_count(&self) -> usize {
        self.segments.len()
    }

    /// Returns a read-only slice of all computed visual segments.
    #[must_use]
    pub fn segments(&self) -> &[WrappedSegment] {
        &self.segments
    }

    /// Converts a logical [`BufferPoint`] into its visual [`WrapPoint`] inside `source_lines`.
    #[must_use]
    pub fn buffer_to_wrap(&self, point: BufferPoint, line_text: &str) -> Option<WrapPoint> {
        let first_seg = *self.row_offsets.get(point.row)?;
        let last_seg = self
            .row_offsets
            .get(point.row + 1)
            .copied()
            .unwrap_or(self.segments.len());

        let clamped_byte = point.col.min(line_text.len());
        for display_row in first_seg..last_seg {
            let seg = &self.segments[display_row];
            let is_last = display_row + 1 == last_seg;
            if clamped_byte < seg.end_byte || is_last {
                let slice_end = clamped_byte.min(seg.end_byte).max(seg.start_byte);
                let col = visual_width(&line_text[seg.start_byte..slice_end], 0, self.config.tab_width);
                return Some(WrapPoint {
                    display_row,
                    display_col: col,
                });
            }
        }
        None
    }

    /// Converts a visual `display_row` back to its owning logical [`BufferPoint`] start.
    #[must_use]
    pub fn wrap_row_to_buffer(&self, display_row: usize) -> Option<BufferPoint> {
        let seg = self.segments.get(display_row)?;
        Some(BufferPoint {
            row: seg.buffer_row,
            col: seg.start_byte,
        })
    }

    fn wrap_single_line(&mut self, buffer_row: usize, line: &str) {
        if !self.config.enabled || line.is_empty() {
            let width = visual_width(line, 0, self.config.tab_width);
            self.segments.push(WrappedSegment {
                buffer_row,
                start_byte: 0,
                end_byte: line.len(),
                display_width: width,
                is_continuation: false,
            });
            return;
        }

        let max_col = self.config.wrap_column;
        let tab_w = self.config.tab_width;
        let mut seg_start = 0usize;
        let mut col = 0usize;
        let mut last_break: Option<(usize, usize)> = None;
        let mut is_continuation = false;

        for (byte_idx, ch) in line.char_indices() {
            let step = char_visual_width(ch, col, tab_w);
            if col > 0 && col.saturating_add(step) > max_col {
                let (end_byte, seg_width) = match last_break {
                    Some((break_byte, break_col)) if break_byte > seg_start => {
                        (break_byte, break_col)
                    }
                    _ => (byte_idx, col),
                };
                self.segments.push(WrappedSegment {
                    buffer_row,
                    start_byte: seg_start,
                    end_byte,
                    display_width: seg_width,
                    is_continuation,
                });
                seg_start = end_byte;
                is_continuation = true;
                last_break = None;
                col = visual_width(&line[seg_start..byte_idx], 0, tab_w);
            }

            col = col.saturating_add(char_visual_width(ch, col, tab_w));
            if ch.is_whitespace() {
                last_break = Some((byte_idx.saturating_add(ch.len_utf8()), col));
            }
        }

        self.segments.push(WrappedSegment {
            buffer_row,
            start_byte: seg_start,
            end_byte: line.len(),
            display_width: col,
            is_continuation,
        });
    }
}

fn char_visual_width(ch: char, current_col: usize, tab_width: usize) -> usize {
    if ch == '\t' {
        tab_width.saturating_sub(current_col % tab_width)
    } else {
        1
    }
}

fn visual_width(slice: &str, start_col: usize, tab_width: usize) -> usize {
    let mut col = start_col;
    for ch in slice.chars() {
        col = col.saturating_add(char_visual_width(ch, col, tab_width));
    }
    col.saturating_sub(start_col)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_at_word_boundaries_and_maps_points() -> Result<()> {
        let mut map = WrapMap::new(WrapConfig {
            enabled: true,
            wrap_column: 12,
            tab_width: 4,
        })?;
        let lines = vec!["alpha beta gamma delta", "short"];
        map.rebuild(lines.iter().copied());

        assert!(map.display_row_count() >= 3);
        let mapped = map.buffer_to_wrap(BufferPoint { row: 0, col: 12 }, lines[0]);
        assert!(mapped.is_some());
        let first_wrapped = mapped.ok_or_else(|| {
            EditorCoreError::InvalidState("expected wrap mapping".to_owned())
        })?;
        assert_eq!(first_wrapped.display_row, 1);

        let back = map.wrap_row_to_buffer(map.display_row_count() - 1);
        assert_eq!(back, Some(BufferPoint { row: 1, col: 0 }));
        Ok(())
    }
}
