//! Module `llm_router::anthropic::cache_control`.
//!
//! Domain responsibility: Anthropic Messages API prompt-caching (`cache_control:
//! {"type":"ephemeral"}`) breakpoint placement across system prompts, tool
//! schemas, and stable conversation prefixes within the 4-breakpoint limit.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{LlmRouterError, Result};

/// Cache lifetime directive supported by Anthropic prompt caching.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CacheTtlKind {
    /// Standard 5-minute ephemeral prompt cache block.
    #[default]
    Ephemeral5m,
    /// Extended 1-hour ephemeral prompt cache block.
    Ephemeral1h,
}

/// Wire JSON object attached to cacheable Anthropic content blocks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnthropicCacheControl {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl: Option<String>,
}

impl From<CacheTtlKind> for AnthropicCacheControl {
    fn from(value: CacheTtlKind) -> Self {
        match value {
            CacheTtlKind::Ephemeral5m => Self {
                kind: "ephemeral".to_owned(),
                ttl: None,
            },
            CacheTtlKind::Ephemeral1h => Self {
                kind: "ephemeral".to_owned(),
                ttl: Some("1h".to_owned()),
            },
        }
    }
}

/// Policy configuring minimum token threshold and breakpoint budget (max 4 per request).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnthropicCachePolicy {
    pub enabled: bool,
    pub min_block_tokens: u32,
    pub max_breakpoints: usize,
    pub ttl: CacheTtlKind,
}

impl Default for AnthropicCachePolicy {
    fn default() -> Self {
        Self {
            enabled: true,
            min_block_tokens: 1_024,
            max_breakpoints: 4,
            ttl: CacheTtlKind::Ephemeral5m,
        }
    }
}

impl AnthropicCachePolicy {
    /// Validates Anthropic API breakpoint limits (`1..=4`).
    pub fn validate(&self) -> Result<()> {
        if self.max_breakpoints == 0 || self.max_breakpoints > 4 {
            return Err(LlmRouterError::InvalidState(
                "Anthropic allows between 1 and 4 cache_control breakpoints".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Logical block candidate evaluated during breakpoint selection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheBreakpointCandidate {
    pub label: String,
    pub estimated_tokens: u32,
    pub is_stable: bool,
}

/// Selects up to `policy.max_breakpoints` indices eligible for `cache_control` tagging.
#[must_use]
pub fn select_cache_breakpoints(
    candidates: &[CacheBreakpointCandidate],
    policy: AnthropicCachePolicy,
) -> Vec<usize> {
    if !policy.enabled || policy.max_breakpoints == 0 {
        return Vec::new();
    }
    let cap = policy.max_breakpoints.min(4);
    let mut selected = Vec::with_capacity(cap);
    let mut accumulated_tokens = 0u32;

    for (idx, cand) in candidates.iter().enumerate() {
        if selected.len() >= cap {
            break;
        }
        if !cand.is_stable {
            continue;
        }
        accumulated_tokens = accumulated_tokens.saturating_add(cand.estimated_tokens);
        if accumulated_tokens >= policy.min_block_tokens {
            selected.push(idx);
            accumulated_tokens = 0;
        }
    }

    debug!(
        target: "llm_router",
        candidates = candidates.len(),
        selected = selected.len(),
        "selected Anthropic prompt cache breakpoints"
    );
    selected
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_breakpoints_on_large_stable_blocks_within_cap() -> Result<()> {
        let policy = AnthropicCachePolicy::default();
        policy.validate()?;
        let blocks = vec![
            CacheBreakpointCandidate {
                label: "tools".to_owned(),
                estimated_tokens: 1_500,
                is_stable: true,
            },
            CacheBreakpointCandidate {
                label: "system".to_owned(),
                estimated_tokens: 1_200,
                is_stable: true,
            },
            CacheBreakpointCandidate {
                label: "latest_user_turn".to_owned(),
                estimated_tokens: 2_000,
                is_stable: false,
            },
        ];

        let chosen = select_cache_breakpoints(&blocks, policy);
        assert_eq!(chosen, vec![0, 1]);
        let wire = AnthropicCacheControl::from(CacheTtlKind::Ephemeral1h);
        assert_eq!(wire.ttl.as_deref(), Some("1h"));
        Ok(())
    }
}
