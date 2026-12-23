//! Module `editor_core::rope::bias`.
//!
//! Domain responsibility: directional affinity (`Bias::Left` / `Bias::Right`)
//! for rope cursors, selections, and anchors across edit splices and surrogate or
//! UTF-8 boundary resolution.

use serde::{Deserialize, Serialize};

/// Directional bias when an offset coincides with a boundary or splice point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bias {
    /// Prefer the position immediately preceding the inserted text or boundary.
    #[default]
    Left,
    /// Prefer the position immediately following the inserted text or boundary.
    Right,
}

impl Bias {
    /// Returns the opposite directional bias.
    #[must_use]
    pub const fn flip(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    /// Resolves an offset `pos` across a single splice replacing `[edit_start..edit_old_end]`
    /// with `new_len` bytes.
    #[must_use]
    pub const fn adjust_offset_on_splice(
        self,
        pos: usize,
        edit_start: usize,
        edit_old_end: usize,
        new_len: usize,
    ) -> usize {
        let old_len = edit_old_end.saturating_sub(edit_start);
        let edit_new_end = edit_start.saturating_add(new_len);

        if pos < edit_start {
            pos
        } else if pos > edit_old_end {
            pos.saturating_sub(old_len).saturating_add(new_len)
        } else if pos == edit_start && old_len == 0 {
            match self {
                Self::Left => edit_start,
                Self::Right => edit_new_end,
            }
        } else {
            match self {
                Self::Left => edit_start,
                Self::Right => edit_new_end,
            }
        }
    }

    /// Snaps `offset` onto a valid UTF-8 character boundary within `text` using `self`
    /// to break ties between floor (`Left`) and ceiling (`Right`).
    #[must_use]
    pub fn snap_utf8_boundary(self, text: &str, offset: usize) -> usize {
        let mut pos = offset.min(text.len());
        match self {
            Self::Left => {
                while pos > 0 && !text.is_char_boundary(pos) {
                    pos -= 1;
                }
                pos
            }
            Self::Right => {
                while pos < text.len() && !text.is_char_boundary(pos) {
                    pos += 1;
                }
                pos
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pure_insertion_respects_left_and_right_bias() {
        assert_eq!(Bias::Left.adjust_offset_on_splice(10, 10, 10, 4), 10);
        assert_eq!(Bias::Right.adjust_offset_on_splice(10, 10, 10, 4), 14);
        assert_eq!(Bias::Left.adjust_offset_on_splice(20, 10, 10, 4), 24);
    }

    #[test]
    fn snap_utf8_boundary_moves_left_or_right() {
        let text = "hi🦀!";
        assert_eq!(Bias::Left.snap_utf8_boundary(text, 4), 2);
        assert_eq!(Bias::Right.snap_utf8_boundary(text, 4), 6);
    }
}
