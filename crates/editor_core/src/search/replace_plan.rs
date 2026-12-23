//! Module `editor_core::search::replace_plan`.
//!
//! Domain responsibility: deterministic multi-span search-and-replace planning,
//! overlap conflict detection, dry-run preview generation, and reverse-order
//! atomic text substitution over buffer slices.

use serde::{Deserialize, Serialize};

use crate::error::{EditorCoreError, Result};

/// Single byte-indexed text substitution planned inside a search-and-replace batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedReplacement {
    pub byte_start: usize,
    pub byte_end: usize,
    pub expected_original: String,
    pub replacement: String,
}

impl PlannedReplacement {
    /// Validates non-inverted span bounds and matching length against `expected_original`.
    pub fn validate(&self) -> Result<()> {
        if self.byte_end < self.byte_start {
            return Err(EditorCoreError::InvalidState(format!(
                "replacement byte range {}..{} is inverted",
                self.byte_start, self.byte_end
            )));
        }
        if self.byte_end - self.byte_start != self.expected_original.len() {
            return Err(EditorCoreError::InvalidState(
                "replacement byte span length does not match expected_original length".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Ordered set of non-overlapping text replacements ready for preview or atomic commit.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReplacePlan {
    edits: Vec<PlannedReplacement>,
}

impl ReplacePlan {
    /// Constructs a validated, ascending-sorted non-overlapping [`ReplacePlan`].
    pub fn from_edits(mut edits: Vec<PlannedReplacement>) -> Result<Self> {
        for edit in &edits {
            edit.validate()?;
        }
        edits.sort_by_key(|e| (e.byte_start, e.byte_end));
        for pair in edits.windows(2) {
            if pair[0].byte_end > pair[1].byte_start {
                return Err(EditorCoreError::InvalidState(format!(
                    "overlapping replacements at byte {}..{} and {}..{}",
                    pair[0].byte_start, pair[0].byte_end, pair[1].byte_start, pair[1].byte_end
                )));
            }
        }
        Ok(Self { edits })
    }

    /// Borrows all ordered planned replacements.
    #[must_use]
    pub fn edits(&self) -> &[PlannedReplacement] {
        &self.edits
    }

    /// Net signed byte delta across all planned replacements.
    #[must_use]
    pub fn net_byte_delta(&self) -> isize {
        self.edits.iter().fold(0isize, |acc, edit| {
            let added = isize::try_from(edit.replacement.len()).unwrap_or(isize::MAX);
            let removed = isize::try_from(edit.expected_original.len()).unwrap_or(isize::MAX);
            acc.saturating_add(added.saturating_sub(removed))
        })
    }

    /// Applies the entire plan atomically to `source`, verifying expected slices and UTF-8 boundaries.
    pub fn apply_to_str(&self, source: &str) -> Result<String> {
        for edit in &self.edits {
            if edit.byte_end > source.len() {
                return Err(EditorCoreError::InvalidState(format!(
                    "replacement range {}..{} exceeds buffer length {}",
                    edit.byte_start,
                    edit.byte_end,
                    source.len()
                )));
            }
            if !source.is_char_boundary(edit.byte_start)
                || !source.is_char_boundary(edit.byte_end)
            {
                return Err(EditorCoreError::InvalidState(
                    "replacement span splits a UTF-8 codepoint boundary".to_owned(),
                ));
            }
            if &source[edit.byte_start..edit.byte_end] != edit.expected_original {
                return Err(EditorCoreError::InvalidState(format!(
                    "stale replace plan at {}..{}: buffer text changed",
                    edit.byte_start, edit.byte_end
                )));
            }
        }

        let mut output = String::with_capacity(
            source
                .len()
                .saturating_add_signed(self.net_byte_delta()),
        );
        let mut cursor = 0usize;
        for edit in &self.edits {
            output.push_str(&source[cursor..edit.byte_start]);
            output.push_str(&edit.replacement);
            cursor = edit.byte_end;
        }
        output.push_str(&source[cursor..]);
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_and_applies_disjoint_replace_plan_atomically() -> Result<()> {
        let src = "fn old_a() { old_a(); }";
        let plan = ReplacePlan::from_edits(vec![
            PlannedReplacement {
                byte_start: 13,
                byte_end: 18,
                expected_original: "old_a".to_owned(),
                replacement: "new_name".to_owned(),
            },
            PlannedReplacement {
                byte_start: 3,
                byte_end: 8,
                expected_original: "old_a".to_owned(),
                replacement: "new_name".to_owned(),
            },
        ])?;
        assert_eq!(plan.net_byte_delta(), 6);
        assert_eq!(plan.apply_to_str(src)?, "fn new_name() { new_name(); }");
        assert!(plan.apply_to_str("fn changed() { old_a(); }").is_err());
        Ok(())
    }

    #[test]
    fn rejects_overlapping_replacements() {
        let res = ReplacePlan::from_edits(vec![
            PlannedReplacement {
                byte_start: 0,
                byte_end: 4,
                expected_original: "abcd".to_owned(),
                replacement: "x".to_owned(),
            },
            PlannedReplacement {
                byte_start: 3,
                byte_end: 5,
                expected_original: "de".to_owned(),
                replacement: "y".to_owned(),
            },
        ]);
        assert!(res.is_err());
    }
}
