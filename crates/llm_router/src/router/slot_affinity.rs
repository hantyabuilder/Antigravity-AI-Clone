//! Module `llm_router::router::slot_affinity`.
//!
//! Domain responsibility: session-key normalization, deterministic FNV-1a routing
//! fingerprints, prefix-hash affinity scoring, and sticky KV-slot preference hints
//! across concurrent agent threads targeting `llama.cpp`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{LlmRouterError, Result};

/// Affinity preference emitted for a routing decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlotAffinityHint {
    pub session_key: String,
    pub preferred_slot: Option<usize>,
    pub prefix_fingerprint: u64,
    pub estimated_reuse_tokens: u64,
    pub allow_eviction: bool,
}

/// Historical cache-reuse record maintained per session key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionAffinityRecord {
    pub session_key: String,
    pub last_slot: usize,
    pub prefix_fingerprint: u64,
    pub cached_prompt_tokens: u64,
    pub last_seen_seq: u64,
    pub hits: u64,
}

/// Configuration bounds governing sticky KV-slot routing decisions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlotAffinityPolicy {
    pub max_tracked_sessions: usize,
    pub stale_after_sequences: u64,
    pub min_reuse_tokens: u64,
    pub prefix_sample_bytes: usize,
}

impl Default for SlotAffinityPolicy {
    fn default() -> Self {
        Self {
            max_tracked_sessions: 256,
            stale_after_sequences: 2_000,
            min_reuse_tokens: 128,
            prefix_sample_bytes: 2048,
        }
    }
}

/// Tracks per-session slot bindings and scores prompt prefix overlap for KV reuse.
#[derive(Debug, Clone)]
pub struct SlotAffinityTracker {
    policy: SlotAffinityPolicy,
    seq: u64,
    records: HashMap<String, SessionAffinityRecord>,
}

impl Default for SlotAffinityTracker {
    fn default() -> Self {
        Self::new(SlotAffinityPolicy::default())
    }
}

impl SlotAffinityTracker {
    /// Creates a new affinity tracker governed by `policy`.
    #[must_use]
    pub fn new(policy: SlotAffinityPolicy) -> Self {
        Self {
            policy,
            seq: 0,
            records: HashMap::new(),
        }
    }

    /// Computes an FNV-1a 64-bit fingerprint over the normalized prompt prefix.
    #[must_use]
    pub fn fingerprint_prefix(&self, prompt_prefix: &str) -> u64 {
        let mut limit = self.policy.prefix_sample_bytes.min(prompt_prefix.len());
        while limit > 0 && !prompt_prefix.is_char_boundary(limit) {
            limit = limit.saturating_sub(1);
        }
        fnv1a64(prompt_prefix[..limit].as_bytes())
    }

    /// Produces a [`SlotAffinityHint`] for `session_key` and `prompt_prefix`.
    pub fn resolve_hint(
        &mut self,
        session_key: &str,
        prompt_prefix: &str,
        estimated_prompt_tokens: u64,
    ) -> Result<SlotAffinityHint> {
        let clean_key = normalize_session_key(session_key)?;
        self.seq = self.seq.saturating_add(1);
        let fp = self.fingerprint_prefix(prompt_prefix);

        let preferred = match self.records.get(&clean_key) {
            Some(rec) => {
                let age = self.seq.saturating_sub(rec.last_seen_seq);
                if age <= self.policy.stale_after_sequences
                    && rec.cached_prompt_tokens >= self.policy.min_reuse_tokens
                {
                    let reuse = if rec.prefix_fingerprint == fp {
                        rec.cached_prompt_tokens.min(estimated_prompt_tokens)
                    } else {
                        rec.cached_prompt_tokens.min(estimated_prompt_tokens) / 4
                    };
                    (Some(rec.last_slot), reuse)
                } else {
                    (None, 0)
                }
            }
            None => (None, 0),
        };

        Ok(SlotAffinityHint {
            session_key: clean_key,
            preferred_slot: preferred.0,
            prefix_fingerprint: fp,
            estimated_reuse_tokens: preferred.1,
            allow_eviction: true,
        })
    }

    /// Records the slot actually assigned and the prompt prefix cached on that slot.
    pub fn record_binding(
        &mut self,
        session_key: &str,
        slot_index: usize,
        prompt_prefix: &str,
        cached_prompt_tokens: u64,
    ) -> Result<()> {
        let clean_key = normalize_session_key(session_key)?;
        self.seq = self.seq.saturating_add(1);
        let fp = self.fingerprint_prefix(prompt_prefix);

        if self.records.len() >= self.policy.max_tracked_sessions
            && !self.records.contains_key(&clean_key)
        {
            self.evict_oldest();
        }

        let hits = self
            .records
            .get(&clean_key)
            .map(|r| r.hits.saturating_add(1))
            .unwrap_or(1);

        self.records.insert(
            clean_key.clone(),
            SessionAffinityRecord {
                session_key: clean_key.clone(),
                last_slot: slot_index,
                prefix_fingerprint: fp,
                cached_prompt_tokens,
                last_seen_seq: self.seq,
                hits,
            },
        );
        debug!(
            target: "llm_router",
            session_key = %clean_key,
            slot_index,
            cached_prompt_tokens,
            "updated slot affinity binding"
        );
        Ok(())
    }

    /// Invalidates all affinity bindings assigned to `slot_index` (e.g., on slot reset).
    pub fn invalidate_slot(&mut self, slot_index: usize) -> usize {
        let before = self.records.len();
        self.records.retain(|_, rec| rec.last_slot != slot_index);
        before.saturating_sub(self.records.len())
    }

    /// Returns the number of tracked session affinity bindings.
    #[must_use]
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Returns `true` if no sessions are currently tracked.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    fn evict_oldest(&mut self) {
        let oldest_key = self
            .records
            .iter()
            .min_by_key(|(_, rec)| rec.last_seen_seq)
            .map(|(k, _)| k.clone());
        if let Some(key) = oldest_key {
            self.records.remove(&key);
        }
    }
}

/// Validates and canonicalizes a caller-supplied session key.
pub fn normalize_session_key(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(LlmRouterError::InvalidState(
            "session_key cannot be empty".to_owned(),
        ));
    }
    if trimmed.len() > 128 {
        return Err(LlmRouterError::InvalidState(format!(
            "session_key exceeds 128 bytes ({})",
            trimmed.len()
        )));
    }
    Ok(trimmed.to_owned())
}

fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sticky_affinity_matches_slot_and_invalidates() -> Result<()> {
        let mut tracker = SlotAffinityTracker::default();
        tracker.record_binding("agent-alpha", 2, "system: rust assistant", 512)?;
        let hint = tracker.resolve_hint("agent-alpha", "system: rust assistant", 600)?;
        assert_eq!(hint.preferred_slot, Some(2));
        assert_eq!(hint.estimated_reuse_tokens, 512);

        let removed = tracker.invalidate_slot(2);
        assert_eq!(removed, 1);
        assert!(tracker.is_empty());
        Ok(())
    }
}
