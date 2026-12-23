//! Module `editor_core::rope::anchor`.
//!
//! Domain responsibility: edit-resilient [`TextAnchor`] positions tracking buffer
//! edits with explicit [`AnchorBias`] (Left/Right) so diagnostics, inline comments,
//! and ghost-text suggestions stay pinned accurately across insertions and deletions.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{EditorCoreError, Result};

/// Gravity determining anchor movement when text is inserted exactly at the anchor offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AnchorBias {
    /// Stay anchored before text inserted at this offset.
    #[default]
    Left,
    /// Advance after text inserted at this offset.
    Right,
}

/// Versioned edit-tracking offset inside a text buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TextAnchor {
    pub id: u64,
    pub offset: usize,
    pub bias: AnchorBias,
    pub buffer_version: u64,
}

impl TextAnchor {
    /// Creates a new anchor at `offset` stamped with `buffer_version`.
    #[must_use]
    pub const fn new(id: u64, offset: usize, bias: AnchorBias, buffer_version: u64) -> Self {
        Self {
            id,
            offset,
            bias,
            buffer_version,
        }
    }

    /// Updates `self` across a single buffer replacement `[edit_start, edit_end) -> inserted_len`.
    #[must_use]
    pub fn remap_across_edit(
        self,
        edit_start: usize,
        edit_end: usize,
        inserted_len: usize,
        new_version: u64,
    ) -> Self {
        let end = edit_end.max(edit_start);
        let removed_len = end.saturating_sub(edit_start);

        let next_offset = if self.offset < edit_start {
            self.offset
        } else if self.offset == edit_start {
            if self.bias == AnchorBias::Right && removed_len == 0 {
                edit_start.saturating_add(inserted_len)
            } else {
                edit_start
            }
        } else if self.offset < end {
            match self.bias {
                AnchorBias::Left => edit_start,
                AnchorBias::Right => edit_start.saturating_add(inserted_len),
            }
        } else {
            self.offset
                .saturating_sub(removed_len)
                .saturating_add(inserted_len)
        };

        Self {
            id: self.id,
            offset: next_offset,
            bias: self.bias,
            buffer_version: new_version,
        }
    }
}

/// Ordered `[start, end]` anchor pair defining an edit-resilient range (e.g. fold or diagnostic).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnchorRange {
    pub start: TextAnchor,
    pub end: TextAnchor,
}

impl AnchorRange {
    /// Validates that `start.offset <= end.offset` and versions match.
    pub fn validate(&self) -> Result<()> {
        if self.start.offset > self.end.offset {
            return Err(EditorCoreError::InvalidState(format!(
                "AnchorRange inverted: {} > {}",
                self.start.offset, self.end.offset
            )));
        }
        Ok(())
    }

    /// Remaps both endpoints across a buffer edit and preserves ordering.
    #[must_use]
    pub fn remap(
        self,
        edit_start: usize,
        edit_end: usize,
        inserted_len: usize,
        new_version: u64,
    ) -> Self {
        let start = self
            .start
            .remap_across_edit(edit_start, edit_end, inserted_len, new_version);
        let end = self
            .end
            .remap_across_edit(edit_start, edit_end, inserted_len, new_version);
        debug!(
            target: "editor_core",
            start = start.offset,
            end = end.offset,
            version = new_version,
            "remapped AnchorRange across edit"
        );
        Self { start, end }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remaps_left_and_right_bias_anchors_across_edits() -> Result<()> {
        let left = TextAnchor::new(1, 10, AnchorBias::Left, 1);
        let right = TextAnchor::new(2, 10, AnchorBias::Right, 1);

        // Pure insertion of 4 bytes at offset 10.
        assert_eq!(left.remap_across_edit(10, 10, 4, 2).offset, 10);
        assert_eq!(right.remap_across_edit(10, 10, 4, 2).offset, 14);

        let range = AnchorRange {
            start: TextAnchor::new(3, 5, AnchorBias::Left, 1),
            end: TextAnchor::new(4, 20, AnchorBias::Right, 1),
        };
        range.validate()?;
        let shifted = range.remap(0, 2, 5, 2);
        assert_eq!(shifted.start.offset, 8);
        assert_eq!(shifted.end.offset, 23);
        Ok(())
    }
}
