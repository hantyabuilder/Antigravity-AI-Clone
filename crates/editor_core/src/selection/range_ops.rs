//! Module `editor_core::selection::range_ops`.
//!
//! Domain responsibility: pure byte-span set algebra (union, intersection,
//! subtraction, coalescence), edit-bias coordinate remapping, and UTF-8
//! character-boundary snapping.

use serde::{Deserialize, Serialize};

/// Canonical normalized byte span `[start, end)` guaranteed to satisfy `start <= end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ByteSpan {
    pub start: usize,
    pub end: usize,
}

impl ByteSpan {
    /// Constructs a normalized span, ordering `a` and `b` automatically.
    #[must_use]
    pub fn new(a: usize, b: usize) -> Self {
        Self {
            start: a.min(b),
            end: a.max(b),
        }
    }

    /// Length of the span in bytes.
    #[must_use]
    pub fn len(self) -> usize {
        self.end.saturating_sub(self.start)
    }

    /// True if the span covers zero bytes (`start == end`).
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.start == self.end
    }

    /// True if `offset` falls within `[start, end]` (or `[start, end)` when strict).
    #[must_use]
    pub fn contains_offset(self, offset: usize) -> bool {
        offset >= self.start && offset < self.end
    }

    /// Returns true if two spans overlap or touch (`self.start <= other.end && other.start <= self.end`).
    #[must_use]
    pub fn touches(self, other: Self) -> bool {
        self.start <= other.end && other.start <= self.end
    }

    /// Returns the intersection of two spans if non-empty (or touching at a point when `allow_empty`).
    #[must_use]
    pub fn intersect(self, other: Self, allow_empty: bool) -> Option<Self> {
        let start = self.start.max(other.start);
        let end = self.end.min(other.end);
        if start < end || (allow_empty && start == end) {
            Some(Self { start, end })
        } else {
            None
        }
    }

    /// Merges two touching/overlapping spans into their bounding union, returning `None` if disjoint.
    #[must_use]
    pub fn merge_if_touching(self, other: Self) -> Option<Self> {
        if self.touches(other) {
            Some(Self {
                start: self.start.min(other.start),
                end: self.end.max(other.end),
            })
        } else {
            None
        }
    }

    /// Subtracts `cut` from `self`, returning zero, one, or two remaining spans.
    #[must_use]
    pub fn subtract(self, cut: Self) -> Vec<Self> {
        if cut.is_empty() || self.end <= cut.start || cut.end <= self.start {
            return vec![self];
        }
        let mut out = Vec::with_capacity(2);
        if self.start < cut.start {
            out.push(Self {
                start: self.start,
                end: cut.start,
            });
        }
        if self.end > cut.end {
            out.push(Self {
                start: cut.end,
                end: self.end,
            });
        }
        out
    }
}

/// Gravity deciding where a point sitting at an insertion boundary moves after an edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bias {
    /// Point sticks to text before the insertion.
    Left,
    /// Point advances past the inserted text.
    Right,
}

/// Sorts and merges all overlapping or adjacent spans in place.
#[must_use]
pub fn coalesce_spans(mut spans: Vec<ByteSpan>) -> Vec<ByteSpan> {
    if spans.is_empty() {
        return spans;
    }
    spans.sort();
    let mut merged = Vec::with_capacity(spans.len());
    for span in spans {
        if let Some(last) = merged.last_mut() {
            if let Some(combined) = last.merge_if_touching(span) {
                *last = combined;
                continue;
            }
        }
        merged.push(span);
    }
    merged
}

/// Maps a byte offset across an edit replacing `[edit_start, edit_end)` with `inserted_len` bytes.
#[must_use]
pub fn map_offset_through_edit(
    offset: usize,
    edit_start: usize,
    edit_end: usize,
    inserted_len: usize,
    bias: Bias,
) -> usize {
    if offset < edit_start {
        return offset;
    }
    if offset == edit_start {
        return if bias == Bias::Right && edit_start == edit_end {
            edit_start.saturating_add(inserted_len)
        } else {
            edit_start
        };
    }
    if offset < edit_end {
        return match bias {
            Bias::Left => edit_start,
            Bias::Right => edit_start.saturating_add(inserted_len),
        };
    }
    let removed = edit_end.saturating_sub(edit_start);
    offset.saturating_sub(removed).saturating_add(inserted_len)
}

/// Maps a [`ByteSpan`] across an edit preserving order and optional boundary expansion.
#[must_use]
pub fn map_span_through_edit(
    span: ByteSpan,
    edit_start: usize,
    edit_end: usize,
    inserted_len: usize,
    start_bias: Bias,
    end_bias: Bias,
) -> ByteSpan {
    let next_start = map_offset_through_edit(span.start, edit_start, edit_end, inserted_len, start_bias);
    let next_end = map_offset_through_edit(span.end, edit_start, edit_end, inserted_len, end_bias);
    ByteSpan::new(next_start, next_end)
}

/// Clamps and aligns an arbitrary byte span to valid UTF-8 character boundaries in `text`.
#[must_use]
pub fn snap_span_to_char_boundaries(text: &str, span: ByteSpan) -> ByteSpan {
    let len = text.len();
    let mut start = span.start.min(len);
    while start > 0 && !text.is_char_boundary(start) {
        start -= 1;
    }
    let mut end = span.end.min(len);
    while end < len && !text.is_char_boundary(end) {
        end += 1;
    }
    ByteSpan::new(start, end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coalesces_intersects_and_subtracts_spans() {
        let coalesced = coalesce_spans(vec![
            ByteSpan::new(10, 15),
            ByteSpan::new(2, 6),
            ByteSpan::new(6, 9),
        ]);
        assert_eq!(coalesced, vec![ByteSpan::new(2, 9), ByteSpan::new(10, 15)]);

        let inter = ByteSpan::new(4, 12).intersect(ByteSpan::new(8, 20), false);
        assert_eq!(inter, Some(ByteSpan::new(8, 12)));

        let rem = ByteSpan::new(2, 12).subtract(ByteSpan::new(5, 8));
        assert_eq!(rem, vec![ByteSpan::new(2, 5), ByteSpan::new(8, 12)]);
    }

    #[test]
    fn maps_spans_through_edits_and_snaps_utf8() {
        let mapped = map_span_through_edit(
            ByteSpan::new(10, 15),
            4,
            6,
            5,
            Bias::Left,
            Bias::Right,
        );
        // Delta = +3 => 13..18
        assert_eq!(mapped, ByteSpan::new(13, 18));

        let text = "a😀b";
        // '😀' spans bytes 1..5
        let snapped = snap_span_to_char_boundaries(text, ByteSpan::new(2, 3));
        assert_eq!(snapped, ByteSpan::new(1, 5));
    }
}
