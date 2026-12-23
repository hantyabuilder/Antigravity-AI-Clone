//! Module `llm_router::router::routing_policy`.
//!
//! Domain responsibility: task-intent and privacy-mode routing policy
//! selecting model tiers, sampling temperatures, token budgets, and
//! local-vs-cloud preferences.

use crate::error::{LlmRouterError, Result};
use crate::router::model_registry::{CapabilityFilter, ModelRegistry};
use crate::router::router::{ProviderKind, RoutingTarget};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Semantic category of an IDE inference workload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskIntent {
    InlineFim,
    ArchitectPlan,
    CodeEdit,
    DiagnosticFix,
    TestSynthesis,
    RepoSummary,
}

/// Data-egress posture configured by the workspace security policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrivacyPosture {
    CloudAllowed,
    PreferLocal,
    StrictOfflineLocalOnly,
}

/// Tunable policy constraints evaluated when planning an inference call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RoutingPolicyConfig {
    pub privacy: PrivacyPosture,
    pub max_fim_tokens: u32,
    pub max_edit_tokens: u32,
    pub max_plan_tokens: u32,
    pub enable_prompt_caching: bool,
    pub deterministic_coding_temp: f32,
}

impl Default for RoutingPolicyConfig {
    fn default() -> Self {
        Self {
            privacy: PrivacyPosture::PreferLocal,
            max_fim_tokens: 256,
            max_edit_tokens: 4_096,
            max_plan_tokens: 8_192,
            enable_prompt_caching: true,
            deterministic_coding_temp: 0.0,
        }
    }
}

impl RoutingPolicyConfig {
    /// Validates finite temperature bounds and non-zero token limits.
    pub fn validate(&self) -> Result<()> {
        if self.max_fim_tokens == 0 || self.max_edit_tokens == 0 || self.max_plan_tokens == 0 {
            return Err(LlmRouterError::InvalidState(
                "routing token ceilings must be greater than zero".to_owned(),
            ));
        }
        if !self.deterministic_coding_temp.is_finite()
            || self.deterministic_coding_temp < 0.0
            || self.deterministic_coding_temp > 1.0
        {
            return Err(LlmRouterError::InvalidState(
                "deterministic_coding_temp must be within [0.0, 1.0]".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Resolved execution parameters derived for a concrete inference request.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResolvedRoutingPolicy {
    pub intent: TaskIntent,
    pub ordered_targets: Vec<RoutingTarget>,
    pub recommended_max_tokens: u32,
    pub recommended_temperature: f32,
    pub require_structured_output: bool,
    pub use_prompt_cache: bool,
}

/// Evaluates [`TaskIntent`] and [`PrivacyPosture`] against [`ModelRegistry`].
#[derive(Debug, Clone)]
pub struct RoutingPolicyEngine {
    config: RoutingPolicyConfig,
}

impl RoutingPolicyEngine {
    /// Creates a validated routing policy engine.
    pub fn new(config: RoutingPolicyConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self { config })
    }

    /// Computes ordered targets and sampling hyperparameters for `intent`.
    pub fn decide(
        &self,
        intent: TaskIntent,
        estimated_prompt_tokens: u32,
        registry: &ModelRegistry,
    ) -> Result<ResolvedRoutingPolicy> {
        let local_only = self.config.privacy == PrivacyPosture::StrictOfflineLocalOnly;

        let (require_tools, require_structured_output, require_thinking, max_tokens, temp) =
            match intent {
                TaskIntent::InlineFim => (
                    false,
                    false,
                    false,
                    self.config.max_fim_tokens,
                    self.config.deterministic_coding_temp,
                ),
                TaskIntent::ArchitectPlan => (
                    false,
                    true,
                    !local_only,
                    self.config.max_plan_tokens,
                    0.1,
                ),
                TaskIntent::CodeEdit | TaskIntent::DiagnosticFix => (
                    true,
                    true,
                    false,
                    self.config.max_edit_tokens,
                    self.config.deterministic_coding_temp,
                ),
                TaskIntent::TestSynthesis => (true, false, false, self.config.max_edit_tokens, 0.1),
                TaskIntent::RepoSummary => (false, false, false, self.config.max_plan_tokens, 0.0),
            };

        let mut targets = registry.select_targets(CapabilityFilter {
            min_context_window: estimated_prompt_tokens.saturating_add(max_tokens),
            require_tools,
            require_structured_output,
            require_thinking,
            local_only,
        });

        if targets.is_empty() {
            return Err(LlmRouterError::InvalidState(format!(
                "no models satisfy intent {:?} under privacy {:?}",
                intent, self.config.privacy
            )));
        }

        if self.config.privacy == PrivacyPosture::PreferLocal {
            targets.sort_by_key(|t| {
                let local_rank = u8::from(t.provider != ProviderKind::LlamaCpp);
                (local_rank, t.priority)
            });
        }

        debug!(
            target: "llm_router",
            ?intent,
            privacy = ?self.config.privacy,
            candidates = targets.len(),
            max_tokens,
            "computed routing policy decision"
        );
        Ok(ResolvedRoutingPolicy {
            intent,
            ordered_targets: targets,
            recommended_max_tokens: max_tokens,
            recommended_temperature: temp,
            require_structured_output,
            use_prompt_cache: self.config.enable_prompt_caching,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_strict_offline_local_only_and_prefers_local_fim() -> Result<()> {
        let reg = ModelRegistry::with_workspace_defaults()?;
        let offline = RoutingPolicyEngine::new(RoutingPolicyConfig {
            privacy: PrivacyPosture::StrictOfflineLocalOnly,
            ..RoutingPolicyConfig::default()
        })?;

        let decision = offline.decide(TaskIntent::DiagnosticFix, 4_000, &reg)?;
        assert_eq!(decision.ordered_targets.len(), 1);
        assert_eq!(decision.ordered_targets[0].provider, ProviderKind::LlamaCpp);
        assert!(decision.require_structured_output);

        let prefer_local = RoutingPolicyEngine::new(RoutingPolicyConfig::default())?;
        let fim = prefer_local.decide(TaskIntent::InlineFim, 512, &reg)?;
        assert_eq!(fim.ordered_targets[0].provider, ProviderKind::LlamaCpp);
        assert_eq!(fim.recommended_max_tokens, 256);
        Ok(())
    }

    #[test]
    fn rejects_zero_token_bounds() {
        let bad = RoutingPolicyConfig {
            max_fim_tokens: 0,
            ..RoutingPolicyConfig::default()
        };
        assert!(RoutingPolicyEngine::new(bad).is_err());
    }
}
