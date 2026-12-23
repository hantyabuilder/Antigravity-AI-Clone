//! Module `llm_router::router::metrics`.
//!
//! Domain responsibility: per-provider request counters, fallback counts,
//! prompt-cache token savings, and aggregate cost telemetry for `LlmRouter`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::router::router::ProviderKind;

/// Cumulative routing counters tracked for one provider backend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ProviderUsageStats {
    pub requests_total: u64,
    pub requests_succeeded: u64,
    pub requests_failed: u64,
    pub fallback_triggers: u64,
    pub prompt_tokens: u64,
    pub cached_prompt_tokens: u64,
    pub completion_tokens: u64,
}

impl ProviderUsageStats {
    /// Prompt cache hit ratio within `[0.0, 1.0]`.
    #[must_use]
    pub fn cache_hit_ratio(&self) -> f64 {
        if self.prompt_tokens == 0 {
            return 0.0;
        }
        let cached = self.cached_prompt_tokens.min(self.prompt_tokens);
        (cached as f64) / (self.prompt_tokens as f64)
    }

    /// Success ratio within `[0.0, 1.0]`.
    #[must_use]
    pub fn success_rate(&self) -> f64 {
        if self.requests_total == 0 {
            return 1.0;
        }
        (self.requests_succeeded as f64) / (self.requests_total as f64)
    }
}

/// Thread-localizable metrics aggregator tracking all inference routes.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RouterMetricsRegistry {
    by_provider: BTreeMap<String, ProviderUsageStats>,
}

impl RouterMetricsRegistry {
    /// Creates an empty router metrics registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records a completed or failed inference dispatch for `provider`.
    pub fn record_outcome(
        &mut self,
        provider: ProviderKind,
        succeeded: bool,
        fallback_triggered: bool,
        prompt_tokens: u64,
        cached_prompt_tokens: u64,
        completion_tokens: u64,
    ) {
        let key = provider_key(provider).to_owned();
        let entry = self.by_provider.entry(key).or_default();
        entry.requests_total = entry.requests_total.saturating_add(1);
        if succeeded {
            entry.requests_succeeded = entry.requests_succeeded.saturating_add(1);
        } else {
            entry.requests_failed = entry.requests_failed.saturating_add(1);
        }
        if fallback_triggered {
            entry.fallback_triggers = entry.fallback_triggers.saturating_add(1);
        }
        entry.prompt_tokens = entry.prompt_tokens.saturating_add(prompt_tokens);
        entry.cached_prompt_tokens = entry
            .cached_prompt_tokens
            .saturating_add(cached_prompt_tokens);
        entry.completion_tokens = entry.completion_tokens.saturating_add(completion_tokens);
    }

    /// Looks up usage counters for `provider`.
    #[must_use]
    pub fn stats_for(&self, provider: ProviderKind) -> ProviderUsageStats {
        self.by_provider
            .get(provider_key(provider))
            .copied()
            .unwrap_or_default()
    }

    /// Totals completion + prompt tokens across all registered providers.
    #[must_use]
    pub fn total_tokens_all_providers(&self) -> u64 {
        self.by_provider.values().fold(0u64, |acc, s| {
            acc.saturating_add(s.prompt_tokens)
                .saturating_add(s.completion_tokens)
        })
    }
}

const fn provider_key(provider: ProviderKind) -> &'static str {
    match provider {
        ProviderKind::LlamaCpp => "llama_cpp",
        ProviderKind::Anthropic => "anthropic",
        ProviderKind::OpenAi => "openai",
        ProviderKind::Gemini => "gemini",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregates_provider_outcomes_and_cache_ratios() {
        let mut reg = RouterMetricsRegistry::new();
        reg.record_outcome(ProviderKind::Anthropic, true, false, 1_000, 800, 200);
        reg.record_outcome(ProviderKind::LlamaCpp, false, true, 500, 0, 0);

        let ant = reg.stats_for(ProviderKind::Anthropic);
        assert!((ant.cache_hit_ratio() - 0.8).abs() < f64::EPSILON);
        assert!((ant.success_rate() - 1.0).abs() < f64::EPSILON);
        assert_eq!(reg.total_tokens_all_providers(), 1_700);
    }
}
