//! Module `editor_core::rope::range`.
//!
//! Domain responsibility: generic half-open spans `[start, end)` over [`Point`] or
//! byte offsets supporting normalization, containment, overlap intersection, and union.

use serde::{Deserialize, Serialize};

use crate::error::{EditorCoreError, Result};

/// Generic half-open coordinate range `[start, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub struct SpanRange<T> {
    pub start: T,
    pub end: T,
}

impl<T: Ord + Copy> SpanRange<T> {
    /// Constructs a canonical range ensuring `start <= end`.
    #[must_use]
    pub fn normalized(a: T, b: T) -> Self {
        if a <= b {
            Self { start: a, end: b }
        } else {
            Self { start: b, end: a }
        }
    }

    /// Validates `self.start <= self.end` strictly without auto-swapping.
    pub fn validate(&self) -> Result<()> {
        if self.end < self.start {
            return Err(EditorCoreError::InvalidState(
                "rope SpanRange end precedes start".to_owned(),
            ));
        }
        Ok(())
    }

    /// Returns `true` when `start == end` (e.g., collapsed caret).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.start == self.end
    }

    /// Returns `true` if `pos` falls inside `[start, end)`.
    #[must_use]
    pub fn contains_point(&self, pos: T) -> bool {
        pos >= self.start && pos < self.end
    }

    /// Returns `true` when `self` and `other` share at least one unit of interior span.
    #[must_use]
    pub fn overlaps(&self, other: &Self) -> bool {
        self.start < other.end && other.start < self.end
    }

    /// Returns the overlapping intersection span if non-empty.
    #[must_use]
    pub fn intersect(&self, other: &Self) -> Option<Self> {
        let start = self.start.max(other.start);
        let end = self.end.min(other.end);
        if start < end {
            Some(Self { start, end })
        } else {
            None
        }
    }

    /// Returns the bounding union covering both spans.
    #[must_use]
    pub fn union(&self, other: &Self) -> Self {
        Self {
            start: self.start.min(other.start),
            end: self.end.max(other.end),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rope::point::Point;

    #[test]
    fn computes_normalization_overlap_intersection_and_union() -> Result<()> {
        let a = SpanRange::normalized(Point::new(2, 8), Point::new(1, 4));
        a.validate()?;
        assert_eq!(a.start, Point::new(1, 4));
        assert_eq!(a.end, Point::new(2, 8));

        let b = SpanRange {
            start: Point::new(2, 0),
            end: Point::new(3, 5),
        };
        assert!(a.overlaps(&b));
        assert_eq!(
            a.intersect(&b),
            Some(SpanRange {
                start: Point::new(2, 0),
                end: Point::new(2, 8),
            })
        );
        assert_eq!(
            a.union(&b),
            SpanRange {
                start: Point::new(1, 4),
                end: Point::new(3, 5),
            }
        );

        let inverted = SpanRange {
            start: 10usize,
            end: 4usize,
        };
        assert!(inverted.validate().is_err());
        Ok(())
    }
}
