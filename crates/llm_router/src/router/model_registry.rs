//! Module `llm_router::router::model_registry`.
//!
//! Domain responsibility: capability-indexed catalog of local `llama.cpp`
//! and cloud inference models, aliases, context limits, and feature flags.

use crate::error::{LlmRouterError, Result};
use crate::router::router::{ProviderKind, RoutingTarget};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tracing::debug;

/// Capability tier used by routing policies to match task complexity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelTier {
    LocalPrivate,
    FastFim,
    BalancedCoding,
    DeepReasoning,
}

/// Complete capability record describing a runnable model endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelSpec {
    pub id: String,
    pub provider: ProviderKind,
    pub tier: ModelTier,
    pub context_window: u32,
    pub max_output_tokens: u32,
    pub supports_tools: bool,
    pub supports_structured_output: bool,
    pub supports_thinking: bool,
    pub supports_prompt_cache: bool,
    pub priority: u16,
}

/// Constraints queried when selecting candidate models from [`ModelRegistry`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CapabilityFilter {
    pub min_context_window: u32,
    pub require_tools: bool,
    pub require_structured_output: bool,
    pub require_thinking: bool,
    pub local_only: bool,
}

/// In-memory catalog of registered models and friendly aliases.
#[derive(Debug, Clone, Default)]
pub struct ModelRegistry {
    models: BTreeMap<String, ModelSpec>,
    aliases: BTreeMap<String, String>,
}

impl ModelRegistry {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a registry pre-populated with standard Antigravity models and aliases.
    pub fn with_workspace_defaults() -> Result<Self> {
        let mut reg = Self::new();
        let defaults = [
            ModelSpec {
                id: "qwen2.5-coder-32b".to_owned(),
                provider: ProviderKind::LlamaCpp,
                tier: ModelTier::LocalPrivate,
                context_window: 32_768,
                max_output_tokens: 4_096,
                supports_tools: true,
                supports_structured_output: true,
                supports_thinking: false,
                supports_prompt_cache: true,
                priority: 10,
            },
            ModelSpec {
                id: "claude-sonnet-4".to_owned(),
                provider: ProviderKind::Anthropic,
                tier: ModelTier::BalancedCoding,
                context_window: 200_000,
                max_output_tokens: 8_192,
                supports_tools: true,
                supports_structured_output: true,
                supports_thinking: true,
                supports_prompt_cache: true,
                priority: 1,
            },
            ModelSpec {
                id: "gpt-5".to_owned(),
                provider: ProviderKind::OpenAi,
                tier: ModelTier::DeepReasoning,
                context_window: 256_000,
                max_output_tokens: 16_384,
                supports_tools: true,
                supports_structured_output: true,
                supports_thinking: true,
                supports_prompt_cache: true,
                priority: 2,
            },
            ModelSpec {
                id: "gemini-2.5-pro".to_owned(),
                provider: ProviderKind::Gemini,
                tier: ModelTier::DeepReasoning,
                context_window: 1_000_000,
                max_output_tokens: 8_192,
                supports_tools: true,
                supports_structured_output: true,
                supports_thinking: true,
                supports_prompt_cache: true,
                priority: 3,
            },
            ModelSpec {
                id: "gemini-2.5-flash".to_owned(),
                provider: ProviderKind::Gemini,
                tier: ModelTier::FastFim,
                context_window: 1_000_000,
                max_output_tokens: 8_192,
                supports_tools: true,
                supports_structured_output: true,
                supports_thinking: false,
                supports_prompt_cache: true,
                priority: 4,
            },
        ];

        for spec in defaults {
            reg.register(spec)?;
        }
        reg.register_alias("local-coder", "qwen2.5-coder-32b")?;
        reg.register_alias("default-coder", "claude-sonnet-4")?;
        reg.register_alias("architect-pro", "gemini-2.5-pro")?;
        Ok(reg)
    }

    /// Validates and inserts or updates a [`ModelSpec`].
    pub fn register(&mut self, spec: ModelSpec) -> Result<()> {
        if spec.id.trim().is_empty() {
            return Err(LlmRouterError::InvalidState(
                "model id cannot be empty".to_owned(),
            ));
        }
        if spec.context_window == 0 || spec.max_output_tokens == 0 {
            return Err(LlmRouterError::InvalidState(format!(
                "model '{}' context_window and max_output_tokens must be > 0",
                spec.id
            )));
        }
        if spec.max_output_tokens > spec.context_window {
            return Err(LlmRouterError::InvalidState(format!(
                "model '{}' max_output_tokens exceeds context_window",
                spec.id
            )));
        }
        debug!(target: "llm_router", model = %spec.id, provider = ?spec.provider, "registered model spec");
        self.models.insert(spec.id.clone(), spec);
        Ok(())
    }

    /// Binds a friendly alias (`default-coder`) to an existing canonical model ID.
    pub fn register_alias(
        &mut self,
        alias: impl Into<String>,
        target_id: impl Into<String>,
    ) -> Result<()> {
        let alias = alias.into();
        let target_id = target_id.into();
        if alias.trim().is_empty() {
            return Err(LlmRouterError::InvalidState(
                "model alias cannot be empty".to_owned(),
            ));
        }
        if !self.models.contains_key(&target_id) {
            return Err(LlmRouterError::NotFound(format!(
                "alias '{alias}' targets unknown model '{target_id}'"
            )));
        }
        self.aliases.insert(alias, target_id);
        Ok(())
    }

    /// Resolves either a canonical ID or alias to its [`ModelSpec`].
    #[must_use]
    pub fn resolve(&self, id_or_alias: &str) -> Option<&ModelSpec> {
        let canonical = self
            .aliases
            .get(id_or_alias)
            .map_or(id_or_alias, String::as_str);
        self.models.get(canonical)
    }

    /// Returns all matching models sorted by ascending priority converted into [`RoutingTarget`].
    #[must_use]
    pub fn select_targets(&self, filter: CapabilityFilter) -> Vec<RoutingTarget> {
        let mut matched: Vec<&ModelSpec> = self
            .models
            .values()
            .filter(|m| {
                if filter.local_only && m.provider != ProviderKind::LlamaCpp {
                    return false;
                }
                if m.context_window < filter.min_context_window {
                    return false;
                }
                if filter.require_tools && !m.supports_tools {
                    return false;
                }
                if filter.require_structured_output && !m.supports_structured_output {
                    return false;
                }
                if filter.require_thinking && !m.supports_thinking {
                    return false;
                }
                true
            })
            .collect();

        matched.sort_by_key(|m| (m.priority, m.id.as_str()));
        matched
            .into_iter()
            .map(|m| RoutingTarget {
                provider: m.provider,
                model: m.id.clone(),
                priority: m.priority,
                supports_structured_output: m.supports_structured_output,
            })
            .collect()
    }

    /// Total number of registered canonical models.
    #[must_use]
    pub fn len(&self) -> usize {
        self.models.len()
    }

    /// Returns `true` when no models are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.models.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_aliases_and_filters_by_context_and_thinking() -> Result<()> {
        let reg = ModelRegistry::with_workspace_defaults()?;
        assert_eq!(
            reg.resolve("architect-pro").map(|m| m.provider),
            Some(ProviderKind::Gemini)
        );

        let large_ctx = reg.select_targets(CapabilityFilter {
            min_context_window: 500_000,
            require_thinking: true,
            ..CapabilityFilter::default()
        });
        assert_eq!(large_ctx.len(), 1);
        assert_eq!(large_ctx[0].model, "gemini-2.5-pro");

        let local = reg.select_targets(CapabilityFilter {
            local_only: true,
            ..CapabilityFilter::default()
        });
        assert_eq!(local.len(), 1);
        assert_eq!(local[0].provider, ProviderKind::LlamaCpp);
        Ok(())
    }

    #[test]
    fn rejects_dangling_alias_or_invalid_window() {
        let mut reg = ModelRegistry::new();
        assert!(reg.register_alias("broken", "missing-model").is_err());

        let invalid = ModelSpec {
            id: "bad".to_owned(),
            provider: ProviderKind::OpenAi,
            tier: ModelTier::FastFim,
            context_window: 1024,
            max_output_tokens: 2048,
            supports_tools: false,
            supports_structured_output: false,
            supports_thinking: false,
            supports_prompt_cache: false,
            priority: 1,
        };
        assert!(reg.register(invalid).is_err());
    }
}
