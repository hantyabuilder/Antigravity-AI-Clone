//! Multi-cursor set with range normalization, overlap merging, sticky columns, and edit shifting.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{EditorCoreError, Result};

/// Stable identifier assigned to an individual caret inside a [`CursorSet`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct CursorId(pub u64);

/// Individual cursor with byte-offset anchor/head selection and optional sticky visual column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cursor {
    pub id: CursorId,
    /// Fixed endpoint of the selection (in UTF-8 byte offsets).
    pub anchor: usize,
    /// Moving caret endpoint (in UTF-8 byte offsets).
    pub head: usize,
    /// Preserved visual column during vertical navigation across shorter lines.
    pub sticky_col: Option<usize>,
}

impl Cursor {
    /// Returns the inclusive start byte offset of this cursor's selection.
    #[must_use]
    pub fn start(&self) -> usize {
        self.anchor.min(self.head)
    }

    /// Returns the exclusive end byte offset of this cursor's selection.
    #[must_use]
    pub fn end(&self) -> usize {
        self.anchor.max(self.head)
    }

    /// Returns `true` when this cursor represents a collapsed caret with no selected span.
    #[must_use]
    pub fn is_collapsed(&self) -> bool {
        self.anchor == self.head
    }

    /// Returns `true` when the head precedes the anchor (backward selection).
    #[must_use]
    pub fn is_reversed(&self) -> bool {
        self.head < self.anchor
    }

    /// Returns `true` if two cursor ranges overlap or touch when both are collapsed.
    #[must_use]
    pub fn overlaps_or_meets(&self, other: &Self) -> bool {
        if self.is_collapsed() && other.is_collapsed() {
            return self.head == other.head;
        }
        if self.is_collapsed() {
            return other.start() <= self.head && self.head <= other.end();
        }
        if other.is_collapsed() {
            return self.start() <= other.head && other.head <= self.end();
        }
        self.start() < other.end() && other.start() < self.end()
    }
}

/// Ordered, non-overlapping collection of active cursors maintaining a designated primary cursor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CursorSet {
    cursors: Vec<Cursor>,
    primary_id: CursorId,
    next_id: u64,
}

impl CursorSet {
    /// Creates a new [`CursorSet`] containing a single collapsed caret at `offset`.
    #[must_use]
    pub fn single(offset: usize) -> Self {
        let primary_id = CursorId(1);
        Self {
            cursors: vec![Cursor {
                id: primary_id,
                anchor: offset,
                head: offset,
                sticky_col: None,
            }],
            primary_id,
            next_id: 2,
        }
    }

    /// Returns a slice of all normalized cursors ordered by `(start, end)`.
    #[must_use]
    pub fn all(&self) -> &[Cursor] {
        &self.cursors
    }

    /// Returns the number of active cursors.
    #[must_use]
    pub fn len(&self) -> usize {
        self.cursors.len()
    }

    /// Always returns `false` for invariant-preserving sets, provided for collection ergonomics.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.cursors.is_empty()
    }

    /// Returns the primary cursor reference.
    pub fn primary(&self) -> Result<&Cursor> {
        self.cursors
            .iter()
            .find(|c| c.id == self.primary_id)
            .or_else(|| self.cursors.first())
            .ok_or_else(|| EditorCoreError::InvalidState("cursor set cannot be empty".to_owned()))
    }

    /// Adds a new cursor range, merging any overlaps while optionally promoting it to primary.
    pub fn add(&mut self, anchor: usize, head: usize, make_primary: bool) -> CursorId {
        let id = CursorId(self.next_id);
        self.next_id = self.next_id.saturating_add(1);
        self.cursors.push(Cursor {
            id,
            anchor,
            head,
            sticky_col: None,
        });
        if make_primary {
            self.primary_id = id;
        }
        self.normalize();
        debug!(target: "editor_core", cursor_count = self.cursors.len(), "added cursor");
        self.primary_id
    }

    /// Collapses the set back down to only the primary cursor.
    pub fn collapse_to_primary(&mut self) -> Result<()> {
        let primary = *self.primary()?;
        self.cursors.clear();
        self.cursors.push(primary);
        self.primary_id = primary.id;
        Ok(())
    }

    /// Clamps every cursor endpoint to `max_len` bytes and re-normalizes overlaps.
    pub fn clamp_to_len(&mut self, max_len: usize) {
        for cursor in &mut self.cursors {
            cursor.anchor = cursor.anchor.min(max_len);
            cursor.head = cursor.head.min(max_len);
        }
        self.normalize();
    }

    /// Adjusts all cursor byte offsets after replacing `[edit_start, edit_start + removed_len)`
    /// with `inserted_len` bytes.
    pub fn shift_for_edit(&mut self, edit_start: usize, removed_len: usize, inserted_len: usize) {
        let edit_end = edit_start.saturating_add(removed_len);
        let new_end = edit_start.saturating_add(inserted_len);

        for cursor in &mut self.cursors {
            cursor.anchor = shift_offset(cursor.anchor, edit_start, edit_end, new_end);
            cursor.head = shift_offset(cursor.head, edit_start, edit_end, new_end);
            cursor.sticky_col = None;
        }
        self.normalize();
    }

    /// Exports raw `(anchor, head)` byte pairs suitable for history snapshots.
    #[must_use]
    pub fn to_ranges(&self) -> Vec<(usize, usize)> {
        self.cursors.iter().map(|c| (c.anchor, c.head)).collect()
    }

    /// Sorts cursors by byte start and merges overlapping or duplicate spans.
    fn normalize(&mut self) {
        if self.cursors.is_empty() {
            let id = CursorId(self.next_id);
            self.next_id = self.next_id.saturating_add(1);
            self.cursors.push(Cursor {
                id,
                anchor: 0,
                head: 0,
                sticky_col: None,
            });
            self.primary_id = id;
            return;
        }

        self.cursors
            .sort_by_key(|c| (c.start(), c.end(), c.id));

        let mut merged: Vec<Cursor> = Vec::with_capacity(self.cursors.len());
        for next in self.cursors.drain(..) {
            if let Some(prev) = merged.last_mut() {
                if prev.overlaps_or_meets(&next) {
                    let start = prev.start().min(next.start());
                    let end = prev.end().max(next.end());
                    let keep_next_id = next.id == self.primary_id;
                    let reversed = if keep_next_id {
                        next.is_reversed()
                    } else {
                        prev.is_reversed()
                    };
                    if keep_next_id {
                        prev.id = next.id;
                    }
                    if reversed {
                        prev.anchor = end;
                        prev.head = start;
                    } else {
                        prev.anchor = start;
                        prev.head = end;
                    }
                    prev.sticky_col = None;
                    continue;
                }
            }
            merged.push(next);
        }

        self.cursors = merged;
        if !self.cursors.iter().any(|c| c.id == self.primary_id) {
            if let Some(first) = self.cursors.first() {
                self.primary_id = first.id;
            }
        }
    }
}

fn shift_offset(offset: usize, edit_start: usize, edit_end: usize, new_end: usize) -> usize {
    if offset <= edit_start {
        offset
    } else if offset >= edit_end {
        offset
            .saturating_sub(edit_end)
            .saturating_add(new_end)
    } else {
        new_end
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_overlapping_cursors_and_preserves_primary() -> Result<()> {
        let mut set = CursorSet::single(5);
        set.add(10, 18, true);
        set.add(14, 22, false);
        set.add(5, 5, false);

        assert_eq!(set.len(), 2);
        assert_eq!(set.all()[0].head, 5);
        assert_eq!(set.all()[1].start(), 10);
        assert_eq!(set.all()[1].end(), 22);
        assert_eq!(set.primary()?.start(), 10);

        set.collapse_to_primary()?;
        assert_eq!(set.len(), 1);
        Ok(())
    }

    #[test]
    fn shifts_offsets_after_insertion_and_deletion() {
        let mut set = CursorSet::single(2);
        set.add(10, 14, false);
        set.shift_for_edit(4, 2, 5); // net +3 bytes after offset 4

        assert_eq!(set.to_ranges(), vec![(2, 2), (13, 17)]);
    }
}
