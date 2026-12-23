//! Normalized selection sets supporting overlap merging, subtraction, and UTF-8 slicing.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{EditorCoreError, Result};

/// Directional byte-offset selection range (`anchor` fixed, `head` moving caret).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionRange {
    pub anchor: usize,
    pub head: usize,
}

impl SelectionRange {
    /// Creates a new selection range spanning from `anchor` to `head`.
    #[must_use]
    pub const fn new(anchor: usize, head: usize) -> Self {
        Self { anchor, head }
    }

    /// Inclusive start byte offset.
    #[must_use]
    pub fn start(&self) -> usize {
        self.anchor.min(self.head)
    }

    /// Exclusive end byte offset.
    #[must_use]
    pub fn end(&self) -> usize {
        self.anchor.max(self.head)
    }

    /// Length of the selected span in bytes.
    #[must_use]
    pub fn len_bytes(&self) -> usize {
        self.end().saturating_sub(self.start())
    }

    /// Returns `true` when zero bytes are selected.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }

    /// Returns `true` when the caret (`head`) lies before the `anchor`.
    #[must_use]
    pub fn is_reversed(&self) -> bool {
        self.head < self.anchor
    }

    /// Returns a copy with `anchor` and `head` swapped.
    #[must_use]
    pub const fn inverted(&self) -> Self {
        Self {
            anchor: self.head,
            head: self.anchor,
        }
    }

    /// Returns `true` when two spans overlap or share a boundary.
    #[must_use]
    pub fn intersects(&self, other: &Self) -> bool {
        self.start() <= other.end() && other.start() <= self.end()
    }
}

/// Sorted, non-overlapping set of selections inside a single buffer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectionSet {
    ranges: Vec<SelectionRange>,
}

impl SelectionSet {
    /// Constructs a selection set from a single range.
    #[must_use]
    pub fn single(range: SelectionRange) -> Self {
        Self {
            ranges: vec![range],
        }
    }

    /// Constructs a normalized set from an arbitrary list of ranges, returning `Err` if empty.
    pub fn from_ranges(ranges: Vec<SelectionRange>) -> Result<Self> {
        if ranges.is_empty() {
            return Err(EditorCoreError::InvalidState(
                "selection set must contain at least one range".to_owned(),
            ));
        }
        let mut set = Self { ranges };
        set.normalize();
        Ok(set)
    }

    /// Adds a range and merges any overlapping or touching selections.
    pub fn add(&mut self, range: SelectionRange) {
        self.ranges.push(range);
        self.normalize();
        debug!(target: "editor_core", count = self.ranges.len(), "merged selection set");
    }

    /// Subtracts `cut` from every active non-empty selection span.
    pub fn subtract(&mut self, cut: SelectionRange) {
        if cut.is_empty() {
            return;
        }
        let cut_s = cut.start();
        let cut_e = cut.end();
        let mut out = Vec::with_capacity(self.ranges.len());

        for r in &self.ranges {
            let s = r.start();
            let e = r.end();
            if e <= cut_s || s >= cut_e {
                out.push(*r);
                continue;
            }
            if s < cut_s {
                out.push(SelectionRange::new(s, cut_s));
            }
            if e > cut_e {
                out.push(SelectionRange::new(cut_e, e));
            }
        }
        if out.is_empty() {
            out.push(SelectionRange::new(cut_s, cut_s));
        }
        self.ranges = out;
        self.normalize();
    }

    /// Expands every range outward to encompass complete lines inside `source`.
    pub fn expand_to_lines(&mut self, source: &str) {
        let len = source.len();
        for r in &mut self.ranges {
            let s = r.start().min(len);
            let e = r.end().min(len);
            let line_start = source[..s].rfind('\n').map_or(0, |idx| idx + 1);
            let line_end = source[e..]
                .find('\n')
                .map_or(len, |rel| e.saturating_add(rel).saturating_add(1));
            *r = if r.is_reversed() {
                SelectionRange::new(line_end, line_start)
            } else {
                SelectionRange::new(line_start, line_end)
            };
        }
        self.normalize();
    }

    /// Inverts direction (`anchor <-> head`) on every selection range.
    pub fn invert_all(&mut self) {
        for r in &mut self.ranges {
            *r = r.inverted();
        }
    }

    /// Extracts UTF-8 string slices for every range, failing explicitly on invalid boundaries.
    pub fn extract_slices<'a>(&self, source: &'a str) -> Result<Vec<&'a str>> {
        let mut out = Vec::with_capacity(self.ranges.len());
        for r in &self.ranges {
            let s = r.start();
            let e = r.end();
            let slice = source.get(s..e).ok_or_else(|| {
                EditorCoreError::InvalidState(format!(
                    "selection range {s}..{e} is out of bounds or splits a UTF-8 codepoint"
                ))
            })?;
            out.push(slice);
        }
        Ok(out)
    }

    /// Total bytes covered across all selections.
    #[must_use]
    pub fn total_selected_bytes(&self) -> usize {
        self.ranges.iter().map(SelectionRange::len_bytes).sum()
    }

    /// Returns a slice of normalized ranges ordered by `(start, end)`.
    #[must_use]
    pub fn ranges(&self) -> &[SelectionRange] {
        &self.ranges
    }

    fn normalize(&mut self) {
        self.ranges.sort_by_key(|r| (r.start(), r.end()));
        let mut merged: Vec<SelectionRange> = Vec::with_capacity(self.ranges.len());
        for next in self.ranges.drain(..) {
            if let Some(prev) = merged.last_mut() {
                if prev.intersects(&next) {
                    let start = prev.start().min(next.start());
                    let end = prev.end().max(next.end());
                    *prev = if prev.is_reversed() {
                        SelectionRange::new(end, start)
                    } else {
                        SelectionRange::new(start, end)
                    };
                    continue;
                }
            }
            merged.push(next);
        }
        self.ranges = merged;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_subtracts_expands_lines_and_slices_utf8() -> Result<()> {
        let src = "alpha\nbeta\ngamma\n";
        let mut set = SelectionSet::from_ranges(vec![
            SelectionRange::new(0, 5),
            SelectionRange::new(3, 8),
        ])?;
        assert_eq!(set.ranges().len(), 1);
        assert_eq!(set.total_selected_bytes(), 8);

        set.expand_to_lines(src);
        assert_eq!(set.extract_slices(src)?, vec!["alpha\nbeta\n"]);

        set.subtract(SelectionRange::new(5, 6));
        assert_eq!(set.extract_slices(src)?, vec!["alpha", "beta\n"]);
        Ok(())
    }
}
