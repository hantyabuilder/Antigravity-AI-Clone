//! Module `editor_core::history::transaction`.
//!
//! Domain responsibility: atomic edit transaction builder that validates
//! non-overlapping byte-range edits, applies them deterministically, preserves
//! before/after selection anchors, and synthesizes exact inverse transactions
//! for lossless undo.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};
use std::ops::Range;

/// Single byte-range replacement within a document transaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TxEdit {
    pub start: usize,
    pub end: usize,
    pub replacement: String,
}

impl TxEdit {
    /// Creates a new replacement edit spanning `[start, end)`.
    #[must_use]
    pub fn new(range: Range<usize>, replacement: impl Into<String>) -> Self {
        Self {
            start: range.start,
            end: range.end,
            replacement: replacement.into(),
        }
    }
}

/// Snapshot of a primary selection range saved with a transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TxSelection {
    pub anchor: usize,
    pub head: usize,
}

/// Immutable committed edit transaction carrying its inverse for undo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommittedTransaction {
    pub id: u64,
    pub label: String,
    pub timestamp_ms: u64,
    pub edits: Vec<TxEdit>,
    pub inverse_edits: Vec<TxEdit>,
    pub selection_before: Vec<TxSelection>,
    pub selection_after: Vec<TxSelection>,
}

/// Fluent builder ensuring edits are sorted, non-overlapping, and invertible.
#[derive(Debug, Clone)]
pub struct TransactionBuilder {
    id: u64,
    label: String,
    timestamp_ms: u64,
    edits: Vec<TxEdit>,
    selection_before: Vec<TxSelection>,
    selection_after: Vec<TxSelection>,
}

impl TransactionBuilder {
    /// Starts a new transaction with explicit metadata.
    #[must_use]
    pub fn new(id: u64, label: impl Into<String>, timestamp_ms: u64) -> Self {
        Self {
            id,
            label: label.into(),
            timestamp_ms,
            edits: Vec::new(),
            selection_before: Vec::new(),
            selection_after: Vec::new(),
        }
    }

    /// Appends a single edit to the transaction.
    pub fn push_edit(&mut self, edit: TxEdit) -> &mut Self {
        self.edits.push(edit);
        self
    }

    /// Records the pre-edit selection state.
    pub fn selection_before(&mut self, selections: Vec<TxSelection>) -> &mut Self {
        self.selection_before = selections;
        self
    }

    /// Records the post-edit selection state.
    pub fn selection_after(&mut self, selections: Vec<TxSelection>) -> &mut Self {
        self.selection_after = selections;
        self
    }

    /// Validates, applies edits against `document`, and returns `(new_text, committed_tx)`.
    pub fn commit(mut self, document: &str) -> Result<(String, CommittedTransaction)> {
        self.edits
            .sort_by(|a, b| a.start.cmp(&b.start).then_with(|| a.end.cmp(&b.end)));

        for edit in &self.edits {
            if edit.start > edit.end || edit.end > document.len() {
                return Err(EditorCoreError::InvalidState(format!(
                    "transaction edit {}..{} out of bounds (len {})",
                    edit.start,
                    edit.end,
                    document.len()
                )));
            }
            if !document.is_char_boundary(edit.start) || !document.is_char_boundary(edit.end) {
                return Err(EditorCoreError::InvalidState(
                    "transaction edit must align with UTF-8 char boundaries".to_owned(),
                ));
            }
        }
        for pair in self.edits.windows(2) {
            if pair[0].end > pair[1].start {
                return Err(EditorCoreError::InvalidState(format!(
                    "overlapping transaction edits: {}..{} and {}..{}",
                    pair[0].start, pair[0].end, pair[1].start, pair[1].end
                )));
            }
        }

        // Compute inverse edits in forward post-edit coordinate space.
        let mut inverse_edits = Vec::with_capacity(self.edits.len());
        let mut shift: isize = 0;
        for edit in &self.edits {
            let deleted = document[edit.start..edit.end].to_owned();
            let inv_start = ((edit.start as isize) + shift).max(0) as usize;
            let inv_end = inv_start.saturating_add(edit.replacement.len());
            inverse_edits.push(TxEdit {
                start: inv_start,
                end: inv_end,
                replacement: deleted,
            });
            shift += (edit.replacement.len() as isize) - ((edit.end - edit.start) as isize);
        }

        let updated = apply_sorted_edits(document, &self.edits)?;
        let tx = CommittedTransaction {
            id: self.id,
            label: self.label,
            timestamp_ms: self.timestamp_ms,
            edits: self.edits,
            inverse_edits,
            selection_before: self.selection_before,
            selection_after: self.selection_after,
        };
        Ok((updated, tx))
    }
}

/// Reverts a previously committed transaction cleanly.
pub fn revert_transaction(document: &str, tx: &CommittedTransaction) -> Result<String> {
    apply_sorted_edits(document, &tx.inverse_edits)
}

fn apply_sorted_edits(document: &str, edits: &[TxEdit]) -> Result<String> {
    let mut out = document.to_owned();
    for edit in edits.iter().rev() {
        if edit.start > edit.end || edit.end > out.len() {
            return Err(EditorCoreError::InvalidState(
                "edit range out of bounds during apply".to_owned(),
            ));
        }
        if !out.is_char_boundary(edit.start) || !out.is_char_boundary(edit.end) {
            return Err(EditorCoreError::InvalidState(
                "edit boundary is not valid UTF-8".to_owned(),
            ));
        }
        out.replace_range(edit.start..edit.end, &edit.replacement);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commit_and_revert_multi_edit_transaction_roundtrip() -> Result<()> {
        let original = "fn alpha() { beta(); }";
        let mut builder = TransactionBuilder::new(1, "rename symbols", 42);
        builder
            .push_edit(TxEdit::new(3..8, "gamma_fn"))
            .push_edit(TxEdit::new(13..17, "delta"));

        let (updated, tx) = builder.commit(original)?;
        assert_eq!(updated, "fn gamma_fn() { delta(); }");

        let reverted = revert_transaction(&updated, &tx)?;
        assert_eq!(reverted, original);
        Ok(())
    }

    #[test]
    fn rejects_overlapping_edits() {
        let mut builder = TransactionBuilder::new(2, "bad", 0);
        builder
            .push_edit(TxEdit::new(0..5, "a"))
            .push_edit(TxEdit::new(4..8, "b"));
        assert!(builder.commit("abcdefghij").is_err());
    }
}
