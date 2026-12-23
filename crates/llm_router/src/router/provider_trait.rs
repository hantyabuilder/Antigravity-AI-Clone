//! Module `llm_router::router::provider_trait`.
//!
//! Domain responsibility: uniform provider capability descriptors, health probe
//! verdicts, and normalized completion dispatch contracts implemented by local
//! `llama.cpp` and cloud LLM adapters.

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::router::router::{CompletionRequest, ProviderKind};

/// Capabilities advertised by an inference provider adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderCapabilities {
    pub provider: ProviderKind,
    pub supports_streaming: bool,
    pub supports_tool_calling: bool,
    pub supports_structured_output: bool,
    pub supports_prompt_caching: bool,
    pub supports_thinking_blocks: bool,
    pub max_context_tokens: usize,
}

/// Synchronous summary returned alongside streamed completion chunks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderDispatchMeta {
    pub provider: ProviderKind,
    pub model_id: String,
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub cached_tokens: u32,
    pub finish_reason: String,
}

/// Uniform contract allowing [`crate::router::router::LlmRouter`] to inspect
/// provider capabilities and validate normalized completion requests.
pub trait LlmProviderAdapter: Send + Sync {
    /// Returns the provider family identifier (`LlamaCpp`, `Anthropic`, etc.).
    fn kind(&self) -> ProviderKind;

    /// Returns static feature support flags and context ceiling.
    fn capabilities(&self) -> ProviderCapabilities;

    /// Validates that `req` satisfies provider-specific limits before network/IPC I/O.
    fn validate_request(&self, req: &CompletionRequest) -> Result<()>;

    /// Estimates prompt + output token footprint for budget enforcement.
    fn estimate_total_tokens(&self, req: &CompletionRequest) -> usize {
        req.estimate_prompt_tokens()
            .saturating_add(req.max_tokens as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::LlmRouterError;
    use crate::router::router::ModelMessage;

    struct StubAdapter;

    impl LlmProviderAdapter for StubAdapter {
        fn kind(&self) -> ProviderKind {
            ProviderKind::LlamaCpp
        }

        fn capabilities(&self) -> ProviderCapabilities {
            ProviderCapabilities {
                provider: ProviderKind::LlamaCpp,
                supports_streaming: true,
                supports_tool_calling: true,
                supports_structured_output: true,
                supports_prompt_caching: true,
                supports_thinking_blocks: false,
                max_context_tokens: 32_768,
            }
        }

        fn validate_request(&self, req: &CompletionRequest) -> Result<()> {
            if self.estimate_total_tokens(req) > self.capabilities().max_context_tokens {
                return Err(LlmRouterError::ContextOverflow {
                    estimated: self.estimate_total_tokens(req),
                    limit: self.capabilities().max_context_tokens,
                });
            }
            Ok(())
        }
    }

    #[test]
    fn validates_adapter_context_ceiling() -> Result<()> {
        let adapter = StubAdapter;
        assert_eq!(adapter.kind(), ProviderKind::LlamaCpp);
        let req = CompletionRequest {
            session_key: "coder-1".to_owned(),
            messages: vec![ModelMessage::user("hello")],
            max_tokens: 256,
            temperature: 0.0,
            output_schema: None,
            stop: Vec::new(),
            prefer_local: true,
        };
        adapter.validate_request(&req)?;

        let huge = CompletionRequest {
            max_tokens: 40_000,
            ..req
        };
        assert!(adapter.validate_request(&huge).is_err());
        Ok(())
    }
}
