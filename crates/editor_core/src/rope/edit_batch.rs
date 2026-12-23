//! Module `editor_core::rope::edit_batch`.
//!
//! Domain responsibility: atomic non-overlapping multi-byte-range edit batching,
//! reverse-order application, and inverse undo patch synthesis for buffers.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Single byte-range replacement targeting a text buffer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ByteEdit {
    pub start_byte: usize,
    pub end_byte: usize,
    pub replacement: String,
}

impl ByteEdit {
    /// Creates a new byte-range replacement `[start_byte, end_byte)`.
    #[must_use]
    pub fn new(start_byte: usize, end_byte: usize, replacement: impl Into<String>) -> Self {
        Self {
            start_byte,
            end_byte,
            replacement: replacement.into(),
        }
    }

    /// Net signed byte delta introduced by this edit.
    #[must_use]
    pub fn byte_delta(&self) -> isize {
        let removed = self.end_byte.saturating_sub(self.start_byte) as isize;
        let inserted = self.replacement.len() as isize;
        inserted - removed
    }
}

/// Result returned after atomically applying a validated [`EditBatch`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppliedEditBatch {
    pub updated_text: String,
    pub inverse_edits: Vec<ByteEdit>,
    pub edit_count: usize,
    pub net_byte_delta: isize,
}

/// Validated collection of sorted, non-overlapping buffer edits.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditBatch {
    edits: Vec<ByteEdit>,
}

impl EditBatch {
    /// Creates an empty [`EditBatch`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Validates `edits` against `source` (bounds, UTF-8 char boundaries, and non-overlap).
    pub fn from_edits(source: &str, mut edits: Vec<ByteEdit>) -> Result<Self> {
        for edit in &edits {
            if edit.start_byte > edit.end_byte || edit.end_byte > source.len() {
                return Err(EditorCoreError::InvalidState(format!(
                    "edit range [{}..{}) out of bounds for {} bytes",
                    edit.start_byte,
                    edit.end_byte,
                    source.len()
                )));
            }
            if !source.is_char_boundary(edit.start_byte) || !source.is_char_boundary(edit.end_byte) {
                return Err(EditorCoreError::InvalidState(format!(
                    "edit range [{}..{}) splits a UTF-8 codepoint",
                    edit.start_byte, edit.end_byte
                )));
            }
        }

        edits.sort_by_key(|e| (e.start_byte, e.end_byte));
        for pair in edits.windows(2) {
            let left = &pair[0];
            let right = &pair[1];
            if right.start_byte < left.end_byte
                || (left.start_byte == right.start_byte
                    && left.end_byte == right.end_byte
                    && left.start_byte == left.end_byte)
            {
                return Err(EditorCoreError::InvalidState(format!(
                    "overlapping edits [{}..{}) and [{}..{})",
                    left.start_byte, left.end_byte, right.start_byte, right.end_byte
                )));
            }
        }

        Ok(Self { edits })
    }

    /// Atomically applies all sorted edits to `source` and synthesizes inverse edits.
    pub fn apply(&self, source: &str) -> Result<AppliedEditBatch> {
        let mut updated = String::with_capacity(source.len());
        let mut inverse = Vec::with_capacity(self.edits.len());
        let mut cursor = 0usize;
        let mut cumulative_shift: isize = 0;

        for edit in &self.edits {
            if edit.end_byte > source.len() {
                return Err(EditorCoreError::InvalidState(
                    "edit batch out of bounds for supplied source".to_owned(),
                ));
            }
            updated.push_str(&source[cursor..edit.start_byte]);
            let post_start = ((edit.start_byte as isize) + cumulative_shift) as usize;
            let removed_text = &source[edit.start_byte..edit.end_byte];
            updated.push_str(&edit.replacement);
            let post_end = post_start + edit.replacement.len();

            inverse.push(ByteEdit {
                start_byte: post_start,
                end_byte: post_end,
                replacement: removed_text.to_owned(),
            });

            cumulative_shift += edit.byte_delta();
            cursor = edit.end_byte;
        }
        updated.push_str(&source[cursor..]);

        debug!(
            target: "editor_core",
            edits = self.edits.len(),
            net_byte_delta = cumulative_shift,
            "applied atomic EditBatch"
        );
        Ok(AppliedEditBatch {
            updated_text: updated,
            inverse_edits: inverse,
            edit_count: self.edits.len(),
            net_byte_delta: cumulative_shift,
        })
    }

    /// Translates an original `byte_offset` in `source` into its post-batch byte offset.
    #[must_use]
    pub fn map_offset(&self, byte_offset: usize) -> usize {
        let mut shifted = byte_offset as isize;
        for edit in &self.edits {
            if byte_offset < edit.start_byte {
                break;
            }
            if byte_offset <= edit.end_byte {
                let base = (edit.start_byte as isize) + (shifted - byte_offset as isize);
                return (base + (edit.replacement.len() as isize)).max(0) as usize;
            }
            shifted += edit.byte_delta();
        }
        shifted.max(0) as usize
    }

    /// Number of edits in the batch.
    #[must_use]
    pub fn len(&self) -> usize {
        self.edits.len()
    }

    /// Returns `true` when the batch contains zero edits.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.edits.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_multi_edit_batch_and_reverses_via_inverse_edits() -> Result<()> {
        let src = "let alpha = 1;\nlet beta = 2;\n";
        let batch = EditBatch::from_edits(
            src,
            vec![
                ByteEdit::new(4, 9, "first_var"),
                ByteEdit::new(19, 23, "second_var"),
            ],
        )?;
        let applied = batch.apply(src)?;
        assert_eq!(applied.updated_text, "let first_var = 1;\nlet second_var = 2;\n");

        let undo = EditBatch::from_edits(&applied.updated_text, applied.inverse_edits)?;
        let restored = undo.apply(&applied.updated_text)?;
        assert_eq!(restored.updated_text, src);
        Ok(())
    }

    #[test]
    fn rejects_overlapping_or_non_utf8_boundary_edits() {
        let src = "αβγ";
        assert!(EditBatch::from_edits(src, vec![ByteEdit::new(1, 2, "x")]).is_err());
        assert!(EditBatch::from_edits(
            "abcdef",
            vec![ByteEdit::new(1, 4, "x"), ByteEdit::new(3, 5, "y")]
        )
        .is_err());
    }
}
