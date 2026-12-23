//! Module `editor_core::history::redo_stack`.
//!
//! Domain responsibility: bounded redo stack supporting both classic linear
//! invalidation and branch-preserving redo archiving so speculative undo/edit
//! forks remain recoverable without unbounded heap growth.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{EditorCoreError, Result};

use super::undo_stack::{AppliedTransaction, UndoTransaction};

/// Strategy applied when a user performs a new edit while redo entries exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RedoMode {
    /// Drops pending redo steps immediately upon any new edit.
    LinearTruncate,
    /// Archives pending redo steps into a navigable branch before clearing the tip.
    #[default]
    BranchPreserving,
}

/// Configuration bounds governing [`RedoStack`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedoStackConfig {
    pub mode: RedoMode,
    pub max_branches: usize,
    pub max_transactions_per_branch: usize,
    pub max_bytes: usize,
}

impl Default for RedoStackConfig {
    fn default() -> Self {
        Self {
            mode: RedoMode::BranchPreserving,
            max_branches: 16,
            max_transactions_per_branch: 512,
            max_bytes: 8 * 1024 * 1024,
        }
    }
}

/// Archived redo timeline preserved when the user forks edit history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedoBranch {
    pub branch_id: u64,
    pub forked_from_tx: Option<u64>,
    pub created_at_ms: u64,
    pub label: String,
    pub transactions: Vec<UndoTransaction>,
}

impl RedoBranch {
    /// Total edit payload bytes held across all transactions in this branch.
    #[must_use]
    pub fn payload_bytes(&self) -> usize {
        self.transactions
            .iter()
            .map(UndoTransaction::payload_bytes)
            .sum()
    }
}

/// Lightweight inspection view of an entry sitting on the active redo tip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RedoEntrySummary {
    pub transaction_id: u64,
    pub label: String,
    pub timestamp_ms: u64,
    pub op_count: usize,
    pub payload_bytes: usize,
}

/// Bounded active redo tip plus optional archived redo branches.
#[derive(Debug, Clone)]
pub struct RedoStack {
    config: RedoStackConfig,
    active: Vec<UndoTransaction>,
    branches: VecDeque<RedoBranch>,
    next_branch_id: u64,
    retained_bytes: usize,
}

impl RedoStack {
    /// Initializes a validated redo stack.
    pub fn new(config: RedoStackConfig) -> Result<Self> {
        if config.max_transactions_per_branch == 0 || config.max_bytes == 0 {
            return Err(EditorCoreError::InvalidState(
                "redo stack limits must be greater than zero".to_owned(),
            ));
        }
        if config.mode == RedoMode::BranchPreserving && config.max_branches == 0 {
            return Err(EditorCoreError::InvalidState(
                "branch-preserving redo mode requires max_branches >= 1".to_owned(),
            ));
        }
        Ok(Self {
            config,
            active: Vec::new(),
            branches: VecDeque::new(),
            next_branch_id: 1,
            retained_bytes: 0,
        })
    }

    /// Pushes a recently undone transaction onto the active redo tip.
    pub fn push_undone(&mut self, tx: UndoTransaction) -> Result<()> {
        let bytes = tx.payload_bytes();
        self.active.push(tx);
        self.retained_bytes = self.retained_bytes.saturating_add(bytes);
        while self.active.len() > self.config.max_transactions_per_branch {
            let dropped = self.active.remove(0);
            self.retained_bytes = self.retained_bytes.saturating_sub(dropped.payload_bytes());
        }
        self.enforce_byte_budget();
        Ok(())
    }

    /// Pops the next transaction to re-apply in forward order.
    pub fn pop_redo(&mut self) -> Option<AppliedTransaction> {
        let tx = self.active.pop()?;
        let bytes = tx.payload_bytes();
        self.retained_bytes = self.retained_bytes.saturating_sub(bytes);
        Some(AppliedTransaction {
            transaction_id: tx.id,
            ops: tx.ops,
            restore_cursors: tx.after_cursors,
        })
    }

    /// Invoked before committing a fresh edit; truncates or archives active redo entries.
    ///
    /// Returns `Some(branch_id)` if an archive branch was created.
    pub fn on_new_edit(&mut self, forked_from_tx: Option<u64>, now_ms: u64) -> Option<u64> {
        if self.active.is_empty() {
            return None;
        }
        match self.config.mode {
            RedoMode::LinearTruncate => {
                self.clear_active();
                None
            }
            RedoMode::BranchPreserving => {
                let id = self.next_branch_id;
                self.next_branch_id = self.next_branch_id.saturating_add(1);
                let label = self
                    .active
                    .last()
                    .map_or_else(|| format!("branch-{id}"), |t| t.label.clone());
                let txs = std::mem::take(&mut self.active);
                let branch = RedoBranch {
                    branch_id: id,
                    forked_from_tx,
                    created_at_ms: now_ms,
                    label,
                    transactions: txs,
                };
                self.branches.push_back(branch);
                while self.branches.len() > self.config.max_branches {
                    if let Some(evicted) = self.branches.pop_front() {
                        self.retained_bytes =
                            self.retained_bytes.saturating_sub(evicted.payload_bytes());
                    }
                }
                self.enforce_byte_budget();
                debug!(target: "editor_core", branch_id = id, "archived forked redo branch");
                Some(id)
            }
        }
    }

    /// Activates an archived redo branch by ID, preserving any current tip if non-empty.
    pub fn switch_branch(&mut self, branch_id: u64, now_ms: u64) -> Result<()> {
        let pos = self
            .branches
            .iter()
            .position(|b| b.branch_id == branch_id)
            .ok_or_else(|| {
                EditorCoreError::InvalidState(format!("redo branch {branch_id} not found"))
            })?;

        let selected = self.branches.remove(pos).ok_or_else(|| {
            EditorCoreError::InvalidState("failed to extract redo branch".to_owned())
        })?;
        let _ = self.on_new_edit(selected.forked_from_tx, now_ms);
        self.active = selected.transactions;
        Ok(())
    }

    /// Returns lightweight summaries of active redo entries from next-to-redo to oldest.
    #[must_use]
    pub fn peek_chain(&self) -> Vec<RedoEntrySummary> {
        self.active
            .iter()
            .rev()
            .map(|tx| RedoEntrySummary {
                transaction_id: tx.id,
                label: tx.label.clone(),
                timestamp_ms: tx.timestamp_ms,
                op_count: tx.ops.len(),
                payload_bytes: tx.payload_bytes(),
            })
            .collect()
    }

    /// Lists archived branches as `(branch_id, label, tx_count)`.
    #[must_use]
    pub fn list_branches(&self) -> Vec<(u64, String, usize)> {
        self.branches
            .iter()
            .map(|b| (b.branch_id, b.label.clone(), b.transactions.len()))
            .collect()
    }

    /// Clears only the active redo tip without discarding archived branches.
    pub fn clear_active(&mut self) {
        let active_bytes: usize = self.active.iter().map(UndoTransaction::payload_bytes).sum();
        self.active.clear();
        self.retained_bytes = self.retained_bytes.saturating_sub(active_bytes);
    }

    /// Clears both active redo tip and all archived branches.
    pub fn clear_all(&mut self) {
        self.active.clear();
        self.branches.clear();
        self.retained_bytes = 0;
    }

    /// Number of transactions currently on the active redo tip.
    #[must_use]
    pub fn len(&self) -> usize {
        self.active.len()
    }

    /// Returns `true` when no transactions exist on the active redo tip.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.active.is_empty()
    }

    /// Total heap bytes retained across active redo tip and archived branches.
    #[must_use]
    pub fn retained_bytes(&self) -> usize {
        self.retained_bytes
    }

    fn enforce_byte_budget(&mut self) {
        while self.retained_bytes > self.config.max_bytes {
            if let Some(evicted) = self.branches.pop_front() {
                self.retained_bytes = self.retained_bytes.saturating_sub(evicted.payload_bytes());
            } else if self.active.len() > 1 {
                let dropped = self.active.remove(0);
                self.retained_bytes = self.retained_bytes.saturating_sub(dropped.payload_bytes());
            } else {
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::history::undo_stack::{CursorMemento, EditOperation};

    fn make_tx(id: u64, label: &str, text: &str) -> UndoTransaction {
        UndoTransaction {
            id,
            label: label.to_owned(),
            timestamp_ms: id * 100,
            ops: vec![EditOperation {
                start_byte: 0,
                removed: String::new(),
                inserted: text.to_owned(),
            }],
            before_cursors: CursorMemento { ranges: vec![(0, 0)] },
            after_cursors: CursorMemento {
                ranges: vec![(text.len(), text.len())],
            },
            force_boundary: true,
        }
    }

    #[test]
    fn archives_and_restores_branches_on_new_edits() -> Result<()> {
        let mut stack = RedoStack::new(RedoStackConfig::default())?;
        stack.push_undone(make_tx(1, "refactor", "let a = 1;"))?;
        stack.push_undone(make_tx(2, "rename", "let b = 2;"))?;
        assert_eq!(stack.len(), 2);

        let branch_id = stack
            .on_new_edit(Some(1), 500)
            .ok_or_else(|| EditorCoreError::InvalidState("expected branch archive".to_owned()))?;
        assert!(stack.is_empty());
        assert_eq!(stack.list_branches().len(), 1);

        stack.switch_branch(branch_id, 600)?;
        assert_eq!(stack.len(), 2);
        let applied = stack
            .pop_redo()
            .ok_or_else(|| EditorCoreError::InvalidState("expected redo step".to_owned()))?;
        assert_eq!(applied.transaction_id, 2);
        Ok(())
    }

    #[test]
    fn linear_mode_truncates_instead_of_branching() -> Result<()> {
        let mut stack = RedoStack::new(RedoStackConfig {
            mode: RedoMode::LinearTruncate,
            ..RedoStackConfig::default()
        })?;
        stack.push_undone(make_tx(1, "type", "abc"))?;
        assert!(stack.on_new_edit(None, 100).is_none());
        assert!(stack.is_empty());
        assert_eq!(stack.retained_bytes(), 0);
        Ok(())
    }
}
