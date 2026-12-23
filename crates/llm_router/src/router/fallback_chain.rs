//! Module `llm_router::router::fallback_chain`.
//!
//! Domain responsibility: deterministic target ranking, capability filtering,
//! and audit logging for multi-provider fallback chains.

use crate::error::{LlmRouterError, Result};
use crate::router::router::{ProviderKind, RouterConfig, RoutingTarget};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use tracing::debug;

/// Rationale why a configured routing target was excluded from a plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SkipReason {
    LocalOnlyPolicy,
    MissingStructuredOutput,
    CircuitOpen,
    DisabledProvider,
}

/// Excluded candidate recorded for routing diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkippedTarget {
    pub provider: ProviderKind,
    pub model: String,
    pub reason: SkipReason,
}

/// Constraints supplied when resolving a [`FallbackPlan`].
#[derive(Debug, Clone, Default)]
pub struct FallbackQuery {
    pub prefer_local: bool,
    pub require_structured_output: bool,
    pub open_circuits: HashSet<ProviderKind>,
    pub disabled_providers: HashSet<ProviderKind>,
}

/// Ordered sequence of eligible targets plus diagnostics for skipped ones.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FallbackPlan {
    pub candidates: Vec<RoutingTarget>,
    pub skipped: Vec<SkippedTarget>,
}

impl FallbackPlan {
    /// Returns the highest-priority runnable target.
    #[must_use]
    pub fn primary(&self) -> Option<&RoutingTarget> {
        self.candidates.first()
    }

    /// Returns secondary fallback targets after the primary candidate.
    #[must_use]
    pub fn backups(&self) -> &[RoutingTarget] {
        if self.candidates.len() <= 1 {
            &[]
        } else {
            &self.candidates[1..]
        }
    }
}

/// Stateless planner resolving ordered fallback chains from [`RouterConfig`].
#[derive(Debug, Clone, Default)]
pub struct FallbackChainPlanner;

impl FallbackChainPlanner {
    /// Resolves and ranks eligible [`RoutingTarget`] entries for `query`.
    pub fn resolve(config: &RouterConfig, query: &FallbackQuery) -> Result<FallbackPlan> {
        let mut candidates = Vec::new();
        let mut skipped = Vec::new();

        for target in &config.targets {
            if config.require_local_only && target.provider != ProviderKind::LlamaCpp {
                skipped.push(SkippedTarget {
                    provider: target.provider,
                    model: target.model.clone(),
                    reason: SkipReason::LocalOnlyPolicy,
                });
                continue;
            }
            if query.disabled_providers.contains(&target.provider) {
                skipped.push(SkippedTarget {
                    provider: target.provider,
                    model: target.model.clone(),
                    reason: SkipReason::DisabledProvider,
                });
                continue;
            }
            if query.open_circuits.contains(&target.provider) {
                skipped.push(SkippedTarget {
                    provider: target.provider,
                    model: target.model.clone(),
                    reason: SkipReason::CircuitOpen,
                });
                continue;
            }
            if query.require_structured_output && !target.supports_structured_output {
                skipped.push(SkippedTarget {
                    provider: target.provider,
                    model: target.model.clone(),
                    reason: SkipReason::MissingStructuredOutput,
                });
                continue;
            }
            candidates.push(target.clone());
        }

        if candidates.is_empty() {
            return Err(LlmRouterError::InvalidState(format!(
                "no eligible routing targets remained ({} skipped)",
                skipped.len()
            )));
        }

        candidates.sort_by_key(|target| {
            let local_boost = if query.prefer_local && target.provider == ProviderKind::LlamaCpp {
                0u8
            } else if !query.prefer_local && target.provider != ProviderKind::LlamaCpp {
                0u8
            } else {
                1u8
            };
            (local_boost, target.priority)
        });

        debug!(
            target: "llm_router",
            eligible = candidates.len(),
            skipped = skipped.len(),
            prefer_local = query.prefer_local,
            "resolved provider fallback chain"
        );
        Ok(FallbackPlan {
            candidates,
            skipped,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_config(local_only: bool) -> RouterConfig {
        RouterConfig {
            targets: vec![
                RoutingTarget {
                    provider: ProviderKind::Anthropic,
                    model: "claude-sonnet-4".to_owned(),
                    priority: 1,
                    supports_structured_output: true,
                },
                RoutingTarget {
                    provider: ProviderKind::LlamaCpp,
                    model: "qwen2.5-coder".to_owned(),
                    priority: 5,
                    supports_structured_output: true,
                },
                RoutingTarget {
                    provider: ProviderKind::OpenAi,
                    model: "gpt-5".to_owned(),
                    priority: 2,
                    supports_structured_output: false,
                },
            ],
            max_retries_per_target: 2,
            retry_backoff_ms: 250,
            require_local_only: local_only,
        }
    }

    #[test]
    fn prefers_local_and_filters_open_circuits_and_capabilities() -> Result<()> {
        let cfg = sample_config(false);
        let mut open = HashSet::new();
        open.insert(ProviderKind::Anthropic);

        let query = FallbackQuery {
            prefer_local: true,
            require_structured_output: true,
            open_circuits: open,
            disabled_providers: HashSet::new(),
        };

        let plan = FallbackChainPlanner::resolve(&cfg, &query)?;
        assert_eq!(plan.candidates.len(), 1);
        assert_eq!(plan.primary().map(|t| t.provider), Some(ProviderKind::LlamaCpp));
        assert_eq!(plan.skipped.len(), 2);
        Ok(())
    }

    #[test]
    fn errors_when_local_only_and_local_disabled() {
        let cfg = sample_config(true);
        let mut disabled = HashSet::new();
        disabled.insert(ProviderKind::LlamaCpp);
        let query = FallbackQuery {
            disabled_providers: disabled,
            ..FallbackQuery::default()
        };
        assert!(FallbackChainPlanner::resolve(&cfg, &query).is_err());
    }
}
