//! Module `llm_router::openai::reasoning_effort`.
//!
//! Domain responsibility: OpenAI reasoning-model (`o3`, `o4-mini`, `gpt-5`)
//! effort tier normalization, model compatibility validation, and summary policy
//! mapping for the Responses API.

use serde::{Deserialize, Serialize};

use crate::error::{LlmRouterError, Result};
use crate::openai::responses_req::{ReasoningEffort, ReasoningParam, ReasoningSummary};

/// Policy governing reasoning effort selection by task complexity tier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReasoningEffortPolicy {
    pub default_effort: ReasoningEffort,
    pub summary_mode: ReasoningSummary,
    pub allow_high_for_planning: bool,
}

impl Default for ReasoningEffortPolicy {
    fn default() -> Self {
        Self {
            default_effort: ReasoningEffort::Medium,
            summary_mode: ReasoningSummary::Concise,
            allow_high_for_planning: true,
        }
    }
}

/// Returns `true` when `model` supports OpenAI `reasoning.effort` parameters.
#[must_use]
pub fn model_supports_reasoning_effort(model: &str) -> bool {
    let lower = model.trim().to_ascii_lowercase();
    lower.starts_with("o1")
        || lower.starts_with("o3")
        || lower.starts_with("o4")
        || lower.starts_with("gpt-5")
}

/// Builds a validated [`ReasoningParam`] for `model` and `requested_effort`.
pub fn build_reasoning_param(
    model: &str,
    requested_effort: ReasoningEffort,
    summary_mode: ReasoningSummary,
) -> Result<ReasoningParam> {
    if !model_supports_reasoning_effort(model) {
        return Err(LlmRouterError::InvalidState(format!(
            "model '{model}' does not support OpenAI reasoning effort parameters"
        )));
    }
    Ok(ReasoningParam {
        effort: requested_effort,
        summary: Some(summary_mode),
    })
}

/// Recommends an effort level based on whether the current agent role is planning/reviewing.
#[must_use]
pub const fn effort_for_task_complexity(
    policy: ReasoningEffortPolicy,
    is_complex_planning: bool,
) -> ReasoningEffort {
    if is_complex_planning && policy.allow_high_for_planning {
        ReasoningEffort::High
    } else {
        policy.default_effort
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_reasoning_capable_models() {
        assert!(model_supports_reasoning_effort("o4-mini"));
        assert!(model_supports_reasoning_effort("gpt-5.2"));
        assert!(!model_supports_reasoning_effort("gpt-4o"));
        assert!(build_reasoning_param("gpt-4o", ReasoningEffort::High, ReasoningSummary::Auto).is_err());
        assert!(build_reasoning_param("o3", ReasoningEffort::High, ReasoningSummary::Detailed).is_ok());
    }
}
