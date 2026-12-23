//! Module `llm_router::router::request_builder`.
//!
//! Domain responsibility: fluent validated construction of normalized
//! [`CompletionRequest`] payloads across local `llama.cpp` and cloud providers.

use crate::error::{LlmRouterError, Result};
use crate::router::router::{CompletionRequest, ModelMessage, ModelRole, ProviderKind, RoutingTarget};

/// Fluent builder for constructing validated [`CompletionRequest`] envelopes.
#[derive(Debug, Clone, Default)]
pub struct RouterRequestBuilder {
    primary: Option<RoutingTarget>,
    fallbacks: Vec<RoutingTarget>,
    messages: Vec<ModelMessage>,
    max_output_tokens: u32,
    temperature: f32,
    stream: bool,
}

impl RouterRequestBuilder {
    /// Creates a builder targeting `primary_provider` and `model`.
    #[must_use]
    pub fn new(primary_provider: ProviderKind, model: impl Into<String>) -> Self {
        Self {
            primary: Some(RoutingTarget {
                provider: primary_provider,
                model: model.into(),
            }),
            fallbacks: Vec::new(),
            messages: Vec::new(),
            max_output_tokens: 4096,
            temperature: 0.2,
            stream: true,
        }
    }

    /// Appends a fallback target evaluated when the primary target fails or trips circuit breaker.
    #[must_use]
    pub fn fallback(mut self, provider: ProviderKind, model: impl Into<String>) -> Self {
        self.fallbacks.push(RoutingTarget {
            provider,
            model: model.into(),
        });
        self
    }

    /// Appends a normalized message with explicit `role` and `content`.
    #[must_use]
    pub fn message(mut self, role: ModelRole, content: impl Into<String>) -> Self {
        self.messages.push(ModelMessage {
            role,
            content: content.into(),
        });
        self
    }

    /// Convenience helper appending a system prompt message.
    #[must_use]
    pub fn system(self, content: impl Into<String>) -> Self {
        self.message(ModelRole::System, content)
    }

    /// Convenience helper appending a user prompt message.
    #[must_use]
    pub fn user(self, content: impl Into<String>) -> Self {
        self.message(ModelRole::User, content)
    }

    /// Sets completion token ceiling.
    #[must_use]
    pub const fn max_output_tokens(mut self, tokens: u32) -> Self {
        self.max_output_tokens = tokens;
        self
    }

    /// Sets sampling temperature.
    #[must_use]
    pub const fn temperature(mut self, temp: f32) -> Self {
        self.temperature = temp;
        self
    }

    /// Enables or disables incremental token streaming.
    #[must_use]
    pub const fn stream(mut self, stream: bool) -> Self {
        self.stream = stream;
        self
    }

    /// Validates fields and produces an immutable [`CompletionRequest`].
    pub fn build(self) -> Result<CompletionRequest> {
        let primary = self.primary.ok_or_else(|| {
            LlmRouterError::InvalidState("routing primary target is required".to_owned())
        })?;
        if primary.model.trim().is_empty() {
            return Err(LlmRouterError::InvalidState(
                "primary model name must not be empty".to_owned(),
            ));
        }
        if self.messages.is_empty() {
            return Err(LlmRouterError::InvalidState(
                "completion request must include at least one message".to_owned(),
            ));
        }
        if self.max_output_tokens == 0 {
            return Err(LlmRouterError::InvalidState(
                "max_output_tokens must be >= 1".to_owned(),
            ));
        }
        if !self.temperature.is_finite() || !(0.0..=2.0).contains(&self.temperature) {
            return Err(LlmRouterError::InvalidState(
                "temperature must be finite within [0.0, 2.0]".to_owned(),
            ));
        }

        Ok(CompletionRequest {
            primary,
            fallbacks: self.fallbacks,
            messages: self.messages,
            max_output_tokens: self.max_output_tokens,
            temperature: self.temperature,
            stream: self.stream,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_validated_request_and_rejects_empty_messages() {
        let invalid = RouterRequestBuilder::new(ProviderKind::LlamaCpp, "qwen2.5-coder").build();
        assert!(invalid.is_err());

        let valid = RouterRequestBuilder::new(ProviderKind::Anthropic, "claude-sonnet-4-6")
            .fallback(ProviderKind::OpenAi, "gpt-4.1")
            .system("You are a Rust systems engineer.")
            .user("Implement rope summary.")
            .max_output_tokens(2048)
            .temperature(0.1)
            .build();
        assert!(valid.is_ok());
        if let Ok(req) = valid {
            assert_eq!(req.fallbacks.len(), 1);
            assert_eq!(req.messages.len(), 2);
        }
    }
}
