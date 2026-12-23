//! Module `editor_core::history::time_coalesce`.
//!
//! Domain responsibility: keystroke boundary heuristics (whitespace/punctuation
//! transitions, idle pause windows, and max-group-size caps) determining whether
//! consecutive [`EditOperation`]s merge into a single undoable typing burst.

use serde::{Deserialize, Serialize};

use crate::error::{EditorCoreError, Result};

use super::undo_stack::EditOperation;

/// Heuristic rules controlling when keystrokes coalesce into one undo transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoalesceRuleConfig {
    pub idle_gap_ms: u64,
    pub max_burst_bytes: usize,
    pub split_on_whitespace_boundary: bool,
    pub split_on_newline: bool,
}

impl Default for CoalesceRuleConfig {
    fn default() -> Self {
        Self {
            idle_gap_ms: 450,
            max_burst_bytes: 256,
            split_on_whitespace_boundary: true,
            split_on_newline: true,
        }
    }
}

impl CoalesceRuleConfig {
    /// Validates non-zero coalescing time window and burst byte budget.
    pub fn validate(self) -> Result<()> {
        if self.idle_gap_ms == 0 || self.max_burst_bytes == 0 {
            return Err(EditorCoreError::InvalidState(
                "coalesce idle_gap_ms and max_burst_bytes must be > 0".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Reason explaining why two adjacent edits either coalesced or started a new undo group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoalesceDecision {
    Merge,
    SplitElapsedGap,
    SplitBurstLimit,
    SplitWhitespaceTransition,
    SplitNewline,
    SplitNonContiguous,
}

/// Evaluates whether `next` at `next_ts_ms` should merge into `prev` recorded at `prev_ts_ms`.
#[must_use]
pub fn evaluate_coalesce_decision(
    cfg: CoalesceRuleConfig,
    prev: &EditOperation,
    prev_ts_ms: u64,
    next: &EditOperation,
    next_ts_ms: u64,
) -> CoalesceDecision {
    if next_ts_ms.saturating_sub(prev_ts_ms) > cfg.idle_gap_ms {
        return CoalesceDecision::SplitElapsedGap;
    }
    if cfg.split_on_newline && (next.inserted.contains('\n') || next.removed.contains('\n')) {
        return CoalesceDecision::SplitNewline;
    }
    let combined_bytes = prev
        .heap_bytes()
        .saturating_add(next.heap_bytes());
    if combined_bytes > cfg.max_burst_bytes {
        return CoalesceDecision::SplitBurstLimit;
    }
    if cfg.split_on_whitespace_boundary
        && is_whitespace_boundary(&prev.inserted, &next.inserted)
    {
        return CoalesceDecision::SplitWhitespaceTransition;
    }
    if prev.try_coalesce(next).is_some() {
        CoalesceDecision::Merge
    } else {
        CoalesceDecision::SplitNonContiguous
    }
}

fn is_whitespace_boundary(prev_inserted: &str, next_inserted: &str) -> bool {
    let Some(last_prev) = prev_inserted.chars().last() else {
        return false;
    };
    let Some(first_next) = next_inserted.chars().next() else {
        return false;
    };
    last_prev.is_whitespace() && !first_next.is_whitespace()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_idle_gaps_whitespace_transitions_and_contiguous_bursts() -> Result<()> {
        let cfg = CoalesceRuleConfig::default();
        cfg.validate()?;

        let op1 = EditOperation {
            start_byte: 0,
            removed: String::new(),
            inserted: "let".to_owned(),
        };
        let op2 = EditOperation {
            start_byte: 3,
            removed: String::new(),
            inserted: " ".to_owned(),
        };
        assert_eq!(
            evaluate_coalesce_decision(cfg, &op1, 1_000, &op2, 1_100),
            CoalesceDecision::Merge
        );

        let op_space = EditOperation {
            start_byte: 0,
            removed: String::new(),
            inserted: "let ".to_owned(),
        };
        let op_word = EditOperation {
            start_byte: 4,
            removed: String::new(),
            inserted: "x".to_owned(),
        };
        assert_eq!(
            evaluate_coalesce_decision(cfg, &op_space, 1_100, &op_word, 1_150),
            CoalesceDecision::SplitWhitespaceTransition
        );
        assert_eq!(
            evaluate_coalesce_decision(cfg, &op1, 1_000, &op2, 2_000),
            CoalesceDecision::SplitElapsedGap
        );
        Ok(())
    }
}
