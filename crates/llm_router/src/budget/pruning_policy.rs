//! Module `llm_router::budget::pruning_policy`.
//!
//! Domain responsibility: priority-aware context window compaction and tool
//! output truncation preserving pinned system instructions and recent turns.

use crate::error::{LlmRouterError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Compaction priority ordering (higher values are retained longest).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RetentionPriority {
    EphemeralLog = 1,
    StaleHistory = 2,
    ToolOutput = 3,
    RepoContext = 4,
    RecentTurn = 5,
    SystemPinned = 6,
}

/// Strategy applied when prompt segments exceed the usable input budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PruningStrategy {
    /// Drops lowest-priority oldest segments first.
    DropLowestPriorityOldest,
    /// Compacts oversized `ToolOutput` blocks before dropping older turns.
    CompactToolOutputsThenDrop,
}

/// Prunable prompt element annotated with ordering, size, and pin status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrunableItem {
    pub id: String,
    pub sequence_order: usize,
    pub priority: RetentionPriority,
    pub tokens: u32,
    pub pinned: bool,
    pub content: String,
}

/// Output produced after applying a [`PruningPolicy`] to candidate prompt items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PruningPlan {
    pub kept_items: Vec<PrunableItem>,
    pub dropped_ids: Vec<String>,
    pub compacted_ids: Vec<String>,
    pub final_tokens: u32,
    pub saved_tokens: u32,
}

/// Configurable compaction engine preventing context-window overflows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PruningPolicy {
    pub strategy: PruningStrategy,
    pub compacted_tool_max_tokens: u32,
}

impl Default for PruningPolicy {
    fn default() -> Self {
        Self {
            strategy: PruningStrategy::CompactToolOutputsThenDrop,
            compacted_tool_max_tokens: 256,
        }
    }
}

impl PruningPolicy {
    /// Compacts `items` so cumulative tokens do not exceed `max_input_tokens`.
    pub fn apply(&self, items: Vec<PrunableItem>, max_input_tokens: u32) -> Result<PruningPlan> {
        let initial_tokens: u32 = items.iter().fold(0u32, |acc, i| acc.saturating_add(i.tokens));
        let pinned_tokens: u32 = items
            .iter()
            .filter(|i| i.pinned || i.priority == RetentionPriority::SystemPinned)
            .fold(0u32, |acc, i| acc.saturating_add(i.tokens));

        if pinned_tokens > max_input_tokens {
            return Err(LlmRouterError::BudgetExceeded {
                requested: u64::from(pinned_tokens),
                remaining: u64::from(max_input_tokens),
            });
        }

        let mut working = items;
        let mut compacted_ids = Vec::new();
        let mut dropped_ids = Vec::new();
        let mut total = initial_tokens;

        // Phase 1: compact oversized non-pinned tool outputs if configured.
        if total > max_input_tokens
            && self.strategy == PruningStrategy::CompactToolOutputsThenDrop
        {
            for item in &mut working {
                if total <= max_input_tokens {
                    break;
                }
                if !item.pinned
                    && item.priority == RetentionPriority::ToolOutput
                    && item.tokens > self.compacted_tool_max_tokens
                {
                    let new_tokens = self.compacted_tool_max_tokens.max(1);
                    let reduction = item.tokens.saturating_sub(new_tokens);
                    item.content = compact_text(&item.content, new_tokens as usize * 3);
                    item.tokens = new_tokens;
                    total = total.saturating_sub(reduction);
                    compacted_ids.push(item.id.clone());
                }
            }
        }

        // Phase 2: build eviction order (lowest priority first, then oldest sequence).
        if total > max_input_tokens {
            let mut eviction_indices: Vec<usize> = working
                .iter()
                .enumerate()
                .filter(|(_, i)| !i.pinned && i.priority != RetentionPriority::SystemPinned)
                .map(|(idx, _)| idx)
                .collect();

            eviction_indices.sort_by_key(|&idx| {
                let item = &working[idx];
                (item.priority, item.sequence_order)
            });

            let mut dropped_mask = vec![false; working.len()];
            for idx in eviction_indices {
                if total <= max_input_tokens {
                    break;
                }
                dropped_mask[idx] = true;
                total = total.saturating_sub(working[idx].tokens);
                dropped_ids.push(working[idx].id.clone());
            }

            let mut retained = Vec::with_capacity(working.len());
            for (idx, item) in working.into_iter().enumerate() {
                if !dropped_mask[idx] {
                    retained.push(item);
                }
            }
            working = retained;
        }

        working.sort_by_key(|i| i.sequence_order);
        let final_tokens = working
            .iter()
            .fold(0u32, |acc, i| acc.saturating_add(i.tokens));
        let saved_tokens = initial_tokens.saturating_sub(final_tokens);

        debug!(
            target: "llm_router",
            final_tokens,
            saved_tokens,
            compacted = compacted_ids.len(),
            dropped = dropped_ids.len(),
            "applied context pruning policy"
        );
        Ok(PruningPlan {
            kept_items: working,
            dropped_ids,
            compacted_ids,
            final_tokens,
            saved_tokens,
        })
    }
}

fn compact_text(input: &str, max_chars: usize) -> String {
    let chars: Vec<char> = input.chars().collect();
    if chars.len() <= max_chars || max_chars < 16 {
        return input.to_owned();
    }
    let half = (max_chars - 12) / 2;
    let head: String = chars[..half].iter().collect();
    let tail: String = chars[chars.len().saturating_sub(half)..].iter().collect();
    format!("{head}\n...[pruned]...\n{tail}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, order: usize, prio: RetentionPriority, tokens: u32, pinned: bool) -> PrunableItem {
        PrunableItem {
            id: id.to_owned(),
            sequence_order: order,
            priority: prio,
            tokens,
            pinned,
            content: "x".repeat(tokens as usize * 3),
        }
    }

    #[test]
    fn compacts_tool_outputs_before_dropping_higher_priority_turns() -> Result<()> {
        let policy = PruningPolicy::default();
        let items = vec![
            item("sys", 0, RetentionPriority::SystemPinned, 500, true),
            item("tool-1", 1, RetentionPriority::ToolOutput, 1_000, false),
            item("recent", 2, RetentionPriority::RecentTurn, 400, false),
        ];

        let plan = policy.apply(items, 1_300)?;
        assert_eq!(plan.compacted_ids, vec!["tool-1"]);
        assert!(plan.dropped_ids.is_empty());
        assert!(plan.final_tokens <= 1_300);
        assert_eq!(plan.kept_items.len(), 3);
        Ok(())
    }

    #[test]
    fn errors_when_pinned_segments_exceed_limit() {
        let policy = PruningPolicy::default();
        let items = vec![item("sys", 0, RetentionPriority::SystemPinned, 2_000, true)];
        assert!(policy.apply(items, 1_000).is_err());
    }
}
