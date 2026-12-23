//! Module `editor_core::rope::point`.
//!
//! Domain responsibility: lexicographically ordered zero-based `(row, col)`
//! buffer coordinates, Saturating line/column arithmetic, clamping helpers,
//! and bidirectional conversion with [`TextPoint`].

use serde::{Deserialize, Serialize};

use crate::rope::buffer::TextPoint;

/// Compact zero-based `(row, column)` text coordinate supporting ordering and clamping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize)]
pub struct Point {
    pub row: usize,
    pub column: usize,
}

impl Point {
    /// Origin `(0, 0)` at the start of line 0.
    pub const ZERO: Self = Self { row: 0, column: 0 };

    /// Constructs a new [`Point`].
    #[must_use]
    pub const fn new(row: usize, column: usize) -> Self {
        Self { row, column }
    }

    /// Returns `true` when at `(0, 0)`.
    #[must_use]
    pub const fn is_zero(self) -> bool {
        self.row == 0 && self.column == 0
    }

    /// Advances `self` across an inserted `text` snippet, tracking embedded newlines.
    #[must_use]
    pub fn advance_by_str(self, text: &str) -> Self {
        let mut row = self.row;
        let mut col = self.column;
        for ch in text.bytes() {
            if ch == b'\n' {
                row = row.saturating_add(1);
                col = 0;
            } else {
                col = col.saturating_add(1);
            }
        }
        Self { row, column: col }
    }

    /// Clamps `self` against the inclusive maximum `(max_row, line_len_bytes)`.
    #[must_use]
    pub fn clamp_to_line_len(self, max_row: usize, line_len_bytes: usize) -> Self {
        if self.row > max_row {
            Self {
                row: max_row,
                column: line_len_bytes,
            }
        } else {
            Self {
                row: self.row,
                column: self.column.min(line_len_bytes),
            }
        }
    }
}

impl From<TextPoint> for Point {
    fn from(tp: TextPoint) -> Self {
        Self {
            row: tp.row,
            column: tp.col,
        }
    }
}

impl From<Point> for TextPoint {
    fn from(pt: Point) -> Self {
        Self {
            row: pt.row,
            col: pt.column,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_advances_and_clamps_points() {
        let p0 = Point::ZERO;
        assert!(p0.is_zero());

        let p1 = p0.advance_by_str("fn main() {\n    let x = 1;");
        assert_eq!(p1, Point::new(1, 14));
        assert!(p0 < p1);

        let clamped = Point::new(1, 99).clamp_to_line_len(5, 14);
        assert_eq!(clamped, Point::new(1, 14));

        let roundtrip: TextPoint = clamped.into();
        assert_eq!(Point::from(roundtrip), clamped);
    }
}
