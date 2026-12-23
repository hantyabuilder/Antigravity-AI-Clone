//! Module `editor_core::rope::summary`.
//!
//! Domain responsibility: associative `TextSummary` monoid aggregated across B-tree
//! rope leaves and internal nodes, tracking byte count, UTF-16 code units, line
//! count, first/last line byte lengths, and longest line width.

use core::ops::{Add, AddAssign};

use serde::{Deserialize, Serialize};

/// Associative metric summary for a contiguous slice of UTF-8 text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TextSummary {
    pub bytes: usize,
    pub chars: usize,
    pub utf16_units: usize,
    pub lines: usize,
    pub first_line_bytes: usize,
    pub last_line_bytes: usize,
    pub longest_line_bytes: usize,
    pub longest_line_row: usize,
}

impl TextSummary {
    /// Identity summary for an empty slice.
    pub const ZERO: Self = Self {
        bytes: 0,
        chars: 0,
        utf16_units: 0,
        lines: 0,
        first_line_bytes: 0,
        last_line_bytes: 0,
        longest_line_bytes: 0,
        longest_line_row: 0,
    };

    /// Computes exact [`TextSummary`] directly from a UTF-8 string slice.
    #[must_use]
    pub fn from_str(text: &str) -> Self {
        let mut lines = 0usize;
        let mut chars = 0usize;
        let mut utf16_units = 0usize;
        let mut first_line_bytes = 0usize;
        let mut current_line_bytes = 0usize;
        let mut longest_line_bytes = 0usize;
        let mut longest_line_row = 0usize;

        for ch in text.chars() {
            chars = chars.saturating_add(1);
            utf16_units = utf16_units.saturating_add(ch.len_utf16());

            if ch == '\n' {
                if lines == 0 {
                    first_line_bytes = current_line_bytes;
                }
                if current_line_bytes > longest_line_bytes {
                    longest_line_bytes = current_line_bytes;
                    longest_line_row = lines;
                }
                lines = lines.saturating_add(1);
                current_line_bytes = 0;
            } else {
                current_line_bytes = current_line_bytes.saturating_add(ch.len_utf8());
            }
        }

        if lines == 0 {
            first_line_bytes = current_line_bytes;
        }
        if current_line_bytes > longest_line_bytes {
            longest_line_bytes = current_line_bytes;
            longest_line_row = lines;
        }

        Self {
            bytes: text.len(),
            chars,
            utf16_units,
            lines,
            first_line_bytes,
            last_line_bytes: current_line_bytes,
            longest_line_bytes,
            longest_line_row,
        }
    }

    /// Combines `self` immediately followed by `rhs` associatively.
    #[must_use]
    pub const fn combine(self, rhs: Self) -> Self {
        if self.bytes == 0 {
            return rhs;
        }
        if rhs.bytes == 0 {
            return self;
        }

        let joined_line_bytes = self.last_line_bytes.saturating_add(rhs.first_line_bytes);
        let first_line_bytes = if self.lines == 0 {
            joined_line_bytes
        } else {
            self.first_line_bytes
        };
        let last_line_bytes = if rhs.lines == 0 {
            joined_line_bytes
        } else {
            rhs.last_line_bytes
        };

        let mut longest_line_bytes = self.longest_line_bytes;
        let mut longest_line_row = self.longest_line_row;

        if joined_line_bytes > longest_line_bytes {
            longest_line_bytes = joined_line_bytes;
            longest_line_row = self.lines;
        }

        if rhs.longest_line_bytes > longest_line_bytes {
            longest_line_bytes = rhs.longest_line_bytes;
            longest_line_row = self.lines.saturating_add(rhs.longest_line_row);
        }

        Self {
            bytes: self.bytes.saturating_add(rhs.bytes),
            chars: self.chars.saturating_add(rhs.chars),
            utf16_units: self.utf16_units.saturating_add(rhs.utf16_units),
            lines: self.lines.saturating_add(rhs.lines),
            first_line_bytes,
            last_line_bytes,
            longest_line_bytes,
            longest_line_row,
        }
    }

    /// Total visible 1-based line count inside this slice (always >= 1 when non-empty).
    #[must_use]
    pub const fn line_count(self) -> usize {
        self.lines.saturating_add(1)
    }
}

impl Add for TextSummary {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        self.combine(rhs)
    }
}

impl AddAssign for TextSummary {
    fn add_assign(&mut self, rhs: Self) {
        *self = self.combine(rhs);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monoid_combine_matches_full_text_summary() {
        let full = "fn alpha() {\n    let rocket = \"🚀\";\n    println!(\"longest_line_here\");\n}\n";
        for split in 0..=full.len() {
            if !full.is_char_boundary(split) {
                continue;
            }
            let left = TextSummary::from_str(&full[..split]);
            let right = TextSummary::from_str(&full[split..]);
            assert_eq!(left + right, TextSummary::from_str(full));
        }
    }
}
