//! Module `editor_core::btree::dimension`.
//!
//! Domain responsibility: coordinate dimensions indexed inside the copy-on-write
//! B-tree (`usize` byte length, [`Point`] row/col, [`Utf16Offset`]), plus additive
//! dimension traits used during cursor seeks.

use crate::rope::point::Point;
use crate::rope::summary::TextSummary;
use crate::rope::utf16_map::Utf16Offset;

/// Monoid summary projection extractable from [`TextSummary`].
pub trait Dimension: Copy + Ord + Default {
    /// Identity element representing zero span.
    fn zero() -> Self;

    /// Projects this dimension value out of an aggregated [`TextSummary`].
    fn from_summary(summary: &TextSummary) -> Self;

    /// Accumulates `rhs` after `self` along the document order.
    fn add_assign(&mut self, rhs: Self);

    /// Returns `true` when `self` matches the zero identity.
    fn is_zero(self) -> bool {
        self == Self::zero()
    }
}

/// Byte-count dimension wrapper for B-tree seeks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct ByteDimension(pub usize);

impl Dimension for ByteDimension {
    fn zero() -> Self {
        Self(0)
    }

    fn from_summary(summary: &TextSummary) -> Self {
        Self(summary.bytes)
    }

    fn add_assign(&mut self, rhs: Self) {
        self.0 = self.0.saturating_add(rhs.0);
    }
}

impl Dimension for Point {
    fn zero() -> Self {
        Self::ZERO
    }

    fn from_summary(summary: &TextSummary) -> Self {
        let row = u32::try_from(summary.lines).unwrap_or(u32::MAX);
        let column = u32::try_from(summary.last_line_bytes).unwrap_or(u32::MAX);
        Self::new(row, column)
    }

    fn add_assign(&mut self, rhs: Self) {
        if rhs.row == 0 {
            self.column = self.column.saturating_add(rhs.column);
        } else {
            self.row = self.row.saturating_add(rhs.row);
            self.column = rhs.column;
        }
    }
}

impl Dimension for Utf16Offset {
    fn zero() -> Self {
        Self(0)
    }

    fn from_summary(summary: &TextSummary) -> Self {
        Self(summary.utf16_units)
    }

    fn add_assign(&mut self, rhs: Self) {
        self.0 = self.0.saturating_add(rhs.0);
    }
}

/// Paired target/output coordinate pair kept in lockstep during a single B-tree descent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DimensionPair<A: Dimension, B: Dimension> {
    pub primary: A,
    pub secondary: B,
}

impl<A: Dimension, B: Dimension> DimensionPair<A, B> {
    /// Extracts both dimensions simultaneously from `summary`.
    #[must_use]
    pub fn from_summary(summary: &TextSummary) -> Self {
        Self {
            primary: A::from_summary(summary),
            secondary: B::from_summary(summary),
        }
    }

    /// Accumulates both dimensions simultaneously.
    pub fn push(&mut self, summary: &TextSummary) {
        self.primary.add_assign(A::from_summary(summary));
        self.secondary.add_assign(B::from_summary(summary));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_dimension_accumulates_lines_and_trailing_columns() {
        let a = TextSummary::from_str("abc\ndef");
        let b = TextSummary::from_str("gh\nij");
        let mut pair = DimensionPair::<ByteDimension, Point>::from_summary(&a);
        pair.push(&b);
        assert_eq!(pair.primary, ByteDimension(12));
        assert_eq!(pair.secondary, Point::new(2, 2));
    }
}
