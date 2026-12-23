//! Transactional undo/redo history stack with time-window coalescing and save-point tracking.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{EditorCoreError, Result};

/// Snapshot of cursor head offsets captured before or after a transaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CursorMemento {
    /// Byte offset of each active caret `(anchor, head)`.
    pub ranges: Vec<(usize, usize)>,
}

/// Atomic text replacement recorded inside an [`UndoTransaction`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditOperation {
    /// Inclusive byte offset where the edit begins.
    pub start_byte: usize,
    /// Text removed from `[start_byte, start_byte + removed.len())`.
    pub removed: String,
    /// Replacement text inserted at `start_byte`.
    pub inserted: String,
}

impl EditOperation {
    /// Returns the exact inverse edit that restores the pre-edit buffer contents.
    #[must_use]
    pub fn invert(&self) -> Self {
        Self {
            start_byte: self.start_byte,
            removed: self.inserted.clone(),
            inserted: self.removed.clone(),
        }
    }

    /// Approximate heap footprint in bytes for memory-budget accounting.
    #[must_use]
    pub fn heap_bytes(&self) -> usize {
        self.removed.len().saturating_add(self.inserted.len())
    }

    /// Attempts to coalesce a contiguous typing or backspace edit into `self`.
    #[must_use]
    pub fn try_coalesce(&self, next: &Self) -> Option<Self> {
        let self_end = self.start_byte.saturating_add(self.inserted.len());

        // Forward single-token insertion immediately after previous insertion.
        if self.removed.is_empty()
            && next.removed.is_empty()
            && next.start_byte == self_end
            && !next.inserted.is_empty()
            && !next.inserted.contains('\n')
        {
            let mut merged = self.inserted.clone();
            merged.push_str(&next.inserted);
            return Some(Self {
                start_byte: self.start_byte,
                removed: String::new(),
                inserted: merged,
            });
        }

        // Backward deletion immediately before previous deletion.
        if self.inserted.is_empty()
            && next.inserted.is_empty()
            && next.start_byte.saturating_add(next.removed.len()) == self.start_byte
            && !next.removed.is_empty()
            && !next.removed.contains('\n')
        {
            let mut merged_removed = next.removed.clone();
            merged_removed.push_str(&self.removed);
            return Some(Self {
                start_byte: next.start_byte,
                removed: merged_removed,
                inserted: String::new(),
            });
        }

        None
    }
}

/// Coalescing and retention policy governing [`UndoStack`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UndoPolicy {
    /// Maximum elapsed milliseconds between edits that may coalesce into one transaction.
    pub coalesce_window_ms: u64,
    /// Upper bound on retained transactions in the undo stack.
    pub max_transactions: usize,
    /// Upper bound on retained edit payload bytes across undo + redo stacks.
    pub max_bytes: usize,
}

impl Default for UndoPolicy {
    fn default() -> Self {
        Self {
            coalesce_window_ms: 450,
            max_transactions: 1_024,
            max_bytes: 16 * 1024 * 1024,
        }
    }
}

/// Grouped set of edits committed together as a single undo/redo step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UndoTransaction {
    pub id: u64,
    pub label: String,
    pub timestamp_ms: u64,
    pub ops: Vec<EditOperation>,
    pub before_cursors: CursorMemento,
    pub after_cursors: CursorMemento,
    pub force_boundary: bool,
}

impl UndoTransaction {
    /// Total heap bytes held by edit payloads in this transaction.
    #[must_use]
    pub fn payload_bytes(&self) -> usize {
        self.ops.iter().map(EditOperation::heap_bytes).sum()
    }
}

/// Output returned when undoing or redoing a transaction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedTransaction {
    pub transaction_id: u64,
    pub ops: Vec<EditOperation>,
    pub restore_cursors: CursorMemento,
}

/// Persistent in-memory undo/redo stack with coalescing, dirty flag, and memory capping.
#[derive(Debug, Clone)]
pub struct UndoStack {
    policy: UndoPolicy,
    undo: VecDeque<UndoTransaction>,
    redo: Vec<UndoTransaction>,
    saved_tx_id: Option<u64>,
    next_id: u64,
    retained_bytes: usize,
}

impl UndoStack {
    /// Constructs a new [`UndoStack`] after validating policy bounds.
    pub fn new(policy: UndoPolicy) -> Result<Self> {
        if policy.max_transactions == 0 || policy.max_bytes == 0 {
            return Err(EditorCoreError::InvalidState(
                "undo policy max_transactions and max_bytes must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            policy,
            undo: VecDeque::new(),
            redo: Vec::new(),
            saved_tx_id: None,
            next_id: 1,
            retained_bytes: 0,
        })
    }

    /// Records a new transaction, coalescing into the top undo entry when permitted.
    pub fn push(
        &mut self,
        label: impl Into<String>,
        timestamp_ms: u64,
        ops: Vec<EditOperation>,
        before_cursors: CursorMemento,
        after_cursors: CursorMemento,
        force_boundary: bool,
    ) -> Result<u64> {
        if ops.is_empty() {
            return Err(EditorCoreError::InvalidState(
                "cannot push an empty undo transaction".to_owned(),
            ));
        }

        self.clear_redo();

        if !force_boundary && ops.len() == 1 {
            if let Some(top) = self.undo.back_mut() {
                if !top.force_boundary
                    && top.ops.len() == 1
                    && timestamp_ms.saturating_sub(top.timestamp_ms)
                        <= self.policy.coalesce_window_ms
                {
                    if let Some(merged) = top.ops[0].try_coalesce(&ops[0]) {
                        let old_bytes = top.payload_bytes();
                        top.ops[0] = merged;
                        top.timestamp_ms = timestamp_ms;
                        top.after_cursors = after_cursors;
                        let new_bytes = top.payload_bytes();
                        self.retained_bytes = self
                            .retained_bytes
                            .saturating_sub(old_bytes)
                            .saturating_add(new_bytes);
                        self.evict_excess();
                        return Ok(top.id);
                    }
                }
            }
        }

        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let tx = UndoTransaction {
            id,
            label: label.into(),
            timestamp_ms,
            ops,
            before_cursors,
            after_cursors,
            force_boundary,
        };
        let bytes = tx.payload_bytes();
        self.undo.push_back(tx);
        self.retained_bytes = self.retained_bytes.saturating_add(bytes);
        self.evict_excess();
        debug!(target: "editor_core", tx_id = id, "recorded undo transaction");
        Ok(id)
    }

    /// Pops the latest transaction and yields inverted edits in reverse order.
    pub fn undo(&mut self) -> Option<AppliedTransaction> {
        let tx = self.undo.pop_back()?;
        let ops = tx.ops.iter().rev().map(EditOperation::invert).collect();
        let applied = AppliedTransaction {
            transaction_id: tx.id,
            ops,
            restore_cursors: tx.before_cursors.clone(),
        };
        self.redo.push(tx);
        Some(applied)
    }

    /// Re-applies the most recently undone transaction in forward order.
    pub fn redo(&mut self) -> Option<AppliedTransaction> {
        let tx = self.redo.pop()?;
        let applied = AppliedTransaction {
            transaction_id: tx.id,
            ops: tx.ops.clone(),
            restore_cursors: tx.after_cursors.clone(),
        };
        self.undo.push_back(tx);
        Some(applied)
    }

    /// Marks the current head transaction as persisted to disk.
    pub fn mark_saved(&mut self) {
        self.saved_tx_id = self.undo.back().map(|tx| tx.id);
    }

    /// Returns `true` when the head transaction differs from the last save point.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.undo.back().map(|tx| tx.id) != self.saved_tx_id
    }

    /// Number of transactions available on the undo stack.
    #[must_use]
    pub fn undo_len(&self) -> usize {
        self.undo.len()
    }

    /// Number of transactions available on the redo stack.
    #[must_use]
    pub fn redo_len(&self) -> usize {
        self.redo.len()
    }

    /// Current retained byte footprint across undo and redo payloads.
    #[must_use]
    pub fn retained_bytes(&self) -> usize {
        self.retained_bytes
    }

    fn clear_redo(&mut self) {
        let redo_bytes: usize = self.redo.iter().map(UndoTransaction::payload_bytes).sum();
        self.redo.clear();
        self.retained_bytes = self.retained_bytes.saturating_sub(redo_bytes);
    }

    fn evict_excess(&mut self) {
        while self.undo.len() > self.policy.max_transactions
            || (self.retained_bytes > self.policy.max_bytes && self.undo.len() > 1)
        {
            if let Some(evicted) = self.undo.pop_front() {
                self.retained_bytes = self.retained_bytes.saturating_sub(evicted.payload_bytes());
                if self.saved_tx_id == Some(evicted.id) {
                    self.saved_tx_id = None;
                }
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cursor(pos: usize) -> CursorMemento {
        CursorMemento {
            ranges: vec![(pos, pos)],
        }
    }

    #[test]
    fn coalesces_typing_tracks_dirty_and_undoes() -> Result<()> {
        let mut stack = UndoStack::new(UndoPolicy::default())?;
        assert!(!stack.is_dirty());

        let id1 = stack.push(
            "type",
            100,
            vec![EditOperation {
                start_byte: 0,
                removed: String::new(),
                inserted: "fn".to_owned(),
            }],
            cursor(0),
            cursor(2),
            false,
        )?;
        let id2 = stack.push(
            "type",
            250,
            vec![EditOperation {
                start_byte: 2,
                removed: String::new(),
                inserted: " main".to_owned(),
            }],
            cursor(2),
            cursor(7),
            false,
        )?;
        assert_eq!(id1, id2);
        assert_eq!(stack.undo_len(), 1);
        assert!(stack.is_dirty());

        stack.mark_saved();
        assert!(!stack.is_dirty());

        let undone = stack.undo().ok_or_else(|| {
            EditorCoreError::InvalidState("expected undo transaction".to_owned())
        })?;
        assert_eq!(undone.ops[0].removed, "fn main");
        assert_eq!(undone.restore_cursors, cursor(0));
        assert!(stack.is_dirty());

        let redone = stack.redo().ok_or_else(|| {
            EditorCoreError::InvalidState("expected redo transaction".to_owned())
        })?;
        assert_eq!(redone.ops[0].inserted, "fn main");
        assert!(!stack.is_dirty());
        Ok(())
    }

    #[test]
    fn evicts_oldest_entries_beyond_policy_cap() -> Result<()> {
        let policy = UndoPolicy {
            coalesce_window_ms: 0,
            max_transactions: 2,
            max_bytes: 1024,
        };
        let mut stack = UndoStack::new(policy)?;
        for idx in 0..4usize {
            stack.push(
                "edit",
                idx as u64 * 1000,
                vec![EditOperation {
                    start_byte: idx,
                    removed: String::new(),
                    inserted: "x".to_owned(),
                }],
                cursor(idx),
                cursor(idx + 1),
                true,
            )?;
        }
        assert_eq!(stack.undo_len(), 2);
        Ok(())
    }
}
