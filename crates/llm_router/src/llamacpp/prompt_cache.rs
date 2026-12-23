//! Module `llm_router::llamacpp::prompt_cache`.
//!
//! Domain responsibility: longest-common-prefix (LCP) diffing against cached KV-slot
//! prompt snapshots, `llama.cpp` `cache_prompt` reuse estimation, and bounded LRU
//! eviction for local prompt fingerprints.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{LlmRouterError, Result};

/// Summary of how much of a candidate prompt matches a slot's cached prefix.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptCacheHit {
    pub slot_id: usize,
    pub matched_bytes: usize,
    pub total_bytes: usize,
    pub estimated_saved_tokens: u64,
    pub should_enable_cache_prompt: bool,
}

#[derive(Debug, Clone)]
struct CachedSlotPrompt {
    slot_id: usize,
    model: String,
    prompt_prefix: String,
    last_used_seq: u64,
}

/// Tracks recent prompt prefixes resident in `llama.cpp` KV slots to avoid full re-eval.
#[derive(Debug, Clone)]
pub struct PromptCacheIndex {
    max_prefix_bytes: usize,
    min_saved_tokens_for_reuse: u64,
    seq: u64,
    slots: HashMap<usize, CachedSlotPrompt>,
}

impl Default for PromptCacheIndex {
    fn default() -> Self {
        Self {
            max_prefix_bytes: 32 * 1024,
            min_saved_tokens_for_reuse: 64,
            seq: 0,
            slots: HashMap::new(),
        }
    }
}

impl PromptCacheIndex {
    /// Creates an index capping retained prompt snapshots at `max_prefix_bytes`.
    pub fn new(max_prefix_bytes: usize, min_saved_tokens_for_reuse: u64) -> Result<Self> {
        if max_prefix_bytes < 128 {
            return Err(LlmRouterError::InvalidState(
                "max_prefix_bytes must be at least 128".to_owned(),
            ));
        }
        Ok(Self {
            max_prefix_bytes,
            min_saved_tokens_for_reuse,
            seq: 0,
            slots: HashMap::new(),
        })
    }

    /// Updates the cached prompt snapshot associated with `slot_id`.
    pub fn record_slot_prompt(&mut self, slot_id: usize, model: &str, prompt: &str) -> Result<()> {
        if model.trim().is_empty() {
            return Err(LlmRouterError::InvalidState(
                "prompt cache model cannot be empty".to_owned(),
            ));
        }
        self.seq = self.seq.saturating_add(1);
        let mut limit = self.max_prefix_bytes.min(prompt.len());
        while limit > 0 && !prompt.is_char_boundary(limit) {
            limit = limit.saturating_sub(1);
        }
        self.slots.insert(
            slot_id,
            CachedSlotPrompt {
                slot_id,
                model: model.to_owned(),
                prompt_prefix: prompt[..limit].to_owned(),
                last_used_seq: self.seq,
            },
        );
        debug!(
            target: "llm_router",
            slot_id,
            cached_bytes = limit,
            "updated llama.cpp prompt cache snapshot"
        );
        Ok(())
    }

    /// Finds the cached slot sharing the longest common UTF-8 prefix with `prompt` for `model`.
    #[must_use]
    pub fn best_match(&self, model: &str, prompt: &str) -> Option<PromptCacheHit> {
        let mut best: Option<PromptCacheHit> = None;
        for entry in self.slots.values() {
            if entry.model != model {
                continue;
            }
            let matched_bytes = common_utf8_prefix_bytes(&entry.prompt_prefix, prompt);
            let estimated_saved_tokens = (matched_bytes / 4) as u64;
            let hit = PromptCacheHit {
                slot_id: entry.slot_id,
                matched_bytes,
                total_bytes: prompt.len(),
                estimated_saved_tokens,
                should_enable_cache_prompt: estimated_saved_tokens
                    >= self.min_saved_tokens_for_reuse,
            };
            let replace = match &best {
                Some(prev) => hit.matched_bytes > prev.matched_bytes,
                None => true,
            };
            if replace {
                best = Some(hit);
            }
        }
        best
    }

    /// Clears the cached prompt state for `slot_id`.
    pub fn evict_slot(&mut self, slot_id: usize) -> bool {
        self.slots.remove(&slot_id).is_some()
    }

    /// Evicts entries untouched for more than `max_age_sequences` turns.
    pub fn prune_stale(&mut self, max_age_sequences: u64) -> usize {
        let current = self.seq;
        let before = self.slots.len();
        self.slots
            .retain(|_, entry| current.saturating_sub(entry.last_used_seq) <= max_age_sequences);
        before.saturating_sub(self.slots.len())
    }
}

/// Computes the longest common prefix byte length aligned to valid UTF-8 boundaries.
#[must_use]
pub fn common_utf8_prefix_bytes(a: &str, b: &str) -> usize {
    let min_len = a.len().min(b.len());
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    let mut i = 0usize;
    while i < min_len && ab[i] == bb[i] {
        i = i.saturating_add(1);
    }
    while i > 0 && (!a.is_char_boundary(i) || !b.is_char_boundary(i)) {
        i = i.saturating_sub(1);
    }
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_longest_prefix_reuse_across_slots() -> Result<()> {
        let mut cache = PromptCacheIndex::new(4096, 8)?;
        let shared = "system: ".to_owned() + &"a".repeat(120);
        cache.record_slot_prompt(0, "qwen32b", "system: unrelated")?;
        cache.record_slot_prompt(3, "qwen32b", &shared)?;

        let query = shared.clone() + "\nuser: refactor crate";
        let hit = cache
            .best_match("qwen32b", &query)
            .ok_or_else(|| LlmRouterError::NotFound("expected cache hit".to_owned()))?;
        assert_eq!(hit.slot_id, 3);
        assert!(hit.should_enable_cache_prompt);
        assert_eq!(hit.matched_bytes, shared.len());
        Ok(())
    }
}
