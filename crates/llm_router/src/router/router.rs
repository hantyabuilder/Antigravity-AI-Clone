//! Core routing engine coordinating local `llama.cpp` slots and cloud fallbacks.

use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::sync::Mutex;
use tracing::{debug, info, warn};

use crate::anthropic::anthropic_client::AnthropicClient;
use crate::budget::token_budget::{TokenBudget, TokenUsage};
use crate::error::{LlmRouterError, Result};
use crate::gemini::gemini_client::GeminiClient;
use crate::llamacpp::kv_slot_pool::KvSlotPool;
use crate::llamacpp::llamacpp_client::LlamaCppClient;
use crate::openai::openai_client::OpenAiClient;
use crate::streaming::event_stream::{EventStreamReceiver, StreamEvent, create_event_stream};

/// Identifies which inference backend executes a completion request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    LlamaCpp,
    Anthropic,
    OpenAi,
    Gemini,
}

/// Conversational role carried inside a normalized model message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModelRole {
    System,
    User,
    Assistant,
    Tool,
}

/// Provider-agnostic message representation routed across backends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelMessage {
    pub role: ModelRole,
    pub content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl ModelMessage {
    /// Creates a new user message.
    #[must_use]
    pub fn user(content: impl Into<String>) -> Self {
        Self {
            role: ModelRole::User,
            content: content.into(),
            name: None,
        }
    }

    /// Creates a new system instruction message.
    #[must_use]
    pub fn system(content: impl Into<String>) -> Self {
        Self {
            role: ModelRole::System,
            content: content.into(),
            name: None,
        }
    }
}

/// Resolved target entry specifying provider, model ID, and retry cap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutingTarget {
    pub provider: ProviderKind,
    pub model: String,
    pub priority: u16,
    pub supports_structured_output: bool,
}

/// Normalized completion request dispatched through [`LlmRouter`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompletionRequest {
    /// Optional agent/session identifier used for KV-cache slot affinity.
    pub session_key: String,
    /// Ordered conversation history.
    pub messages: Vec<ModelMessage>,
    /// Maximum tokens to generate.
    pub max_tokens: u32,
    /// Sampling temperature (`0.0` for deterministic coding outputs).
    pub temperature: f32,
    /// Optional JSON Schema enforced via GBNF (local) or structured output (cloud).
    pub output_schema: Option<serde_json::Value>,
    /// Optional stop sequences.
    pub stop: Vec<String>,
    /// Prefer local inference before cloud fallbacks when available.
    pub prefer_local: bool,
}

impl CompletionRequest {
    /// Estimates prompt tokens using a conservative 4-chars-per-token heuristic.
    #[must_use]
    pub fn estimate_prompt_tokens(&self) -> u64 {
        let chars: usize = self
            .messages
            .iter()
            .map(|m| m.content.len().saturating_add(16))
            .sum();
        ((chars / 4).max(1)) as u64
    }

    /// Formats messages into a deterministic ChatML-compatible prompt string.
    #[must_use]
    pub fn format_prompt(&self) -> String {
        let mut out = String::new();
        for msg in &self.messages {
            let role = match msg.role {
                ModelRole::System => "system",
                ModelRole::User => "user",
                ModelRole::Assistant => "assistant",
                ModelRole::Tool => "tool",
            };
            out.push_str("<|im_start|>");
            out.push_str(role);
            out.push('\n');
            out.push_str(&msg.content);
            out.push_str("<|im_end|>\n");
        }
        out.push_str("<|im_start|>assistant\n");
        out
    }
}

/// Normalized response returned by any provider backend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionResponse {
    pub provider: ProviderKind,
    pub model: String,
    pub text: String,
    pub stop_reason: String,
    pub usage: TokenUsage,
    pub slot_id: Option<u32>,
}

/// Router configuration controlling fallback ordering and retry policy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouterConfig {
    pub targets: Vec<RoutingTarget>,
    pub max_retries_per_target: usize,
    pub retry_backoff_ms: u64,
    pub require_local_only: bool,
}

impl Default for RouterConfig {
    fn default() -> Self {
        Self {
            targets: vec![RoutingTarget {
                provider: ProviderKind::LlamaCpp,
                model: "local-default".to_owned(),
                priority: 0,
                supports_structured_output: true,
            }],
            max_retries_per_target: 1,
            retry_backoff_ms: 250,
            require_local_only: false,
        }
    }
}

/// Collection of optional provider clients registered with [`LlmRouter`].
#[derive(Debug, Clone, Default)]
pub struct ProviderClients {
    pub llamacpp: Option<LlamaCppClient>,
    pub anthropic: Option<AnthropicClient>,
    pub openai: Option<OpenAiClient>,
    pub gemini: Option<GeminiClient>,
}

/// Multi-model router managing fallback chains, budget reservations, and slot affinity.
#[derive(Debug)]
pub struct LlmRouter {
    config: RouterConfig,
    clients: ProviderClients,
    slot_pool: Arc<KvSlotPool>,
    budget: Arc<Mutex<TokenBudget>>,
}

impl LlmRouter {
    /// Builds a new router instance after validating routing targets.
    pub fn new(
        config: RouterConfig,
        clients: ProviderClients,
        slot_pool: KvSlotPool,
        budget: TokenBudget,
    ) -> Result<Self> {
        if config.targets.is_empty() {
            return Err(LlmRouterError::InvalidState(
                "router requires at least one configured target".to_owned(),
            ));
        }

        let mut sorted_config = config;
        sorted_config.targets.sort_by_key(|t| t.priority);

        Ok(Self {
            config: sorted_config,
            clients,
            slot_pool: Arc::new(slot_pool),
            budget: Arc::new(Mutex::new(budget)),
        })
    }

    /// Dispatches a completion request against prioritized targets with budget enforcement.
    pub async fn complete(&self, request: &CompletionRequest) -> Result<CompletionResponse> {
        if request.messages.is_empty() {
            return Err(LlmRouterError::InvalidState(
                "completion request requires at least one message".to_owned(),
            ));
        }

        let reserved_tokens = request
            .estimate_prompt_tokens()
            .saturating_add(u64::from(request.max_tokens));

        {
            let mut guard = self.budget.lock().await;
            guard.reserve(reserved_tokens)?;
        }

        let targets = self.ordered_targets(request.prefer_local);
        let mut last_error: Option<LlmRouterError> = None;

        for target in targets {
            if self.config.require_local_only && target.provider != ProviderKind::LlamaCpp {
                continue;
            }

            let attempts = self.config.max_retries_per_target.saturating_add(1);
            for attempt in 0..attempts {
                debug!(
                    target: "llm_router",
                    provider = ?target.provider,
                    model = %target.model,
                    session = %request.session_key,
                    attempt,
                    "dispatching completion request"
                );

                match self.dispatch_target(&target, request).await {
                    Ok(response) => {
                        let mut guard = self.budget.lock().await;
                        guard.settle(reserved_tokens, response.usage);
                        info!(
                            target: "llm_router",
                            provider = ?response.provider,
                            model = %response.model,
                            prompt_tokens = response.usage.prompt_tokens,
                            completion_tokens = response.usage.completion_tokens,
                            "completion succeeded"
                        );
                        return Ok(response);
                    }
                    Err(err) => {
                        warn!(
                            target: "llm_router",
                            provider = ?target.provider,
                            model = %target.model,
                            attempt,
                            error = %err,
                            "completion attempt failed"
                        );
                        last_error = Some(err);
                        if attempt + 1 < attempts {
                            tokio::time::sleep(Duration::from_millis(
                                self.config.retry_backoff_ms.saturating_mul((attempt + 1) as u64),
                            ))
                            .await;
                        }
                    }
                }
            }
        }

        {
            let mut guard = self.budget.lock().await;
            guard.release(reserved_tokens);
        }

        Err(last_error.unwrap_or_else(|| {
            LlmRouterError::NotFound("no eligible routing targets available".to_owned())
        }))
    }

    /// Streams a completion request as normalized [`StreamEvent`] items.
    pub async fn stream(&self, request: CompletionRequest) -> Result<EventStreamReceiver> {
        let client = self
            .clients
            .llamacpp
            .clone()
            .ok_or_else(|| LlmRouterError::NotFound("local llama.cpp client not configured".to_owned()))?;

        let reserved_tokens = request
            .estimate_prompt_tokens()
            .saturating_add(u64::from(request.max_tokens));

        {
            let mut guard = self.budget.lock().await;
            guard.reserve(reserved_tokens)?;
        }

        let slot_pool = Arc::clone(&self.slot_pool);
        let budget = Arc::clone(&self.budget);
        let (sender, receiver) = create_event_stream(64);

        tokio::spawn(async move {
            let lease = match slot_pool.acquire(&request.session_key) {
                Ok(lease) => lease,
                Err(err) => {
                    let mut guard = budget.lock().await;
                    guard.release(reserved_tokens);
                    let _ = sender.send(Err(err)).await;
                    return;
                }
            };

            let slot_id = lease.slot_id();
            let result = client.stream_completion(&request, slot_id, &sender).await;

            match result {
                Ok(usage) => {
                    lease.mark_prompt_hash(usage.prompt_tokens);
                    let mut guard = budget.lock().await;
                    guard.settle(reserved_tokens, usage);
                    let _ = sender
                        .send(Ok(StreamEvent::Completed {
                            usage,
                            stop_reason: "stop".to_owned(),
                        }))
                        .await;
                }
                Err(err) => {
                    let mut guard = budget.lock().await;
                    guard.release(reserved_tokens);
                    let _ = sender.send(Err(err)).await;
                }
            }
        });

        Ok(receiver)
    }

    /// Returns a cloned handle to the shared KV-cache slot pool.
    #[must_use]
    pub fn slot_pool(&self) -> Arc<KvSlotPool> {
        Arc::clone(&self.slot_pool)
    }

    /// Returns the current token budget handle.
    #[must_use]
    pub fn budget(&self) -> Arc<Mutex<TokenBudget>> {
        Arc::clone(&self.budget)
    }

    fn ordered_targets(&self, prefer_local: bool) -> Vec<RoutingTarget> {
        let mut targets = self.config.targets.clone();
        if prefer_local {
            targets.sort_by_key(|t| {
                let locality_rank = if t.provider == ProviderKind::LlamaCpp {
                    0u8
                } else {
                    1u8
                };
                (locality_rank, t.priority)
            });
        }
        targets
    }

    async fn dispatch_target(
        &self,
        target: &RoutingTarget,
        request: &CompletionRequest,
    ) -> Result<CompletionResponse> {
        match target.provider {
            ProviderKind::LlamaCpp => {
                let client = self.clients.llamacpp.as_ref().ok_or_else(|| {
                    LlmRouterError::NotFound("llama.cpp client not configured".to_owned())
                })?;
                let lease = self.slot_pool.acquire(&request.session_key)?;
                let slot_id = lease.slot_id();
                let resp = client.complete(request, slot_id).await?;
                let usage = TokenUsage {
                    prompt_tokens: u64::from(resp.tokens_evaluated),
                    completion_tokens: u64::from(resp.tokens_predicted),
                    cached_tokens: resp.tokens_cached.map(u64::from).unwrap_or(0),
                };
                lease.mark_prompt_hash(usage.prompt_tokens);
                Ok(CompletionResponse {
                    provider: ProviderKind::LlamaCpp,
                    model: target.model.clone(),
                    text: resp.content,
                    stop_reason: resp.stop_type.unwrap_or_else(|| "stop".to_owned()),
                    usage,
                    slot_id: Some(slot_id),
                })
            }
            ProviderKind::Anthropic => {
                let client = self.clients.anthropic.as_ref().ok_or_else(|| {
                    LlmRouterError::NotFound("Anthropic client not configured".to_owned())
                })?;
                client.complete(request, Some(&target.model)).await
            }
            ProviderKind::OpenAi => {
                let client = self.clients.openai.as_ref().ok_or_else(|| {
                    LlmRouterError::NotFound("OpenAI client not configured".to_owned())
                })?;
                client.complete(request, Some(&target.model)).await
            }
            ProviderKind::Gemini => {
                let client = self.clients.gemini.as_ref().ok_or_else(|| {
                    LlmRouterError::NotFound("Gemini client not configured".to_owned())
                })?;
                client.complete(request, Some(&target.model)).await
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_formatting_preserves_role_order() {
        let req = CompletionRequest {
            session_key: "agent-alpha".to_owned(),
            messages: vec![
                ModelMessage::system("Be concise."),
                ModelMessage::user("Implement Rope."),
            ],
            max_tokens: 512,
            temperature: 0.0,
            output_schema: None,
            stop: Vec::new(),
            prefer_local: true,
        };
        let prompt = req.format_prompt();
        assert!(prompt.contains("<|im_start|>system\nBe concise.<|im_end|>"));
        assert!(prompt.contains("<|im_start|>user\nImplement Rope.<|im_end|>"));
        assert!(prompt.ends_with("<|im_start|>assistant\n"));
    }

    #[test]
    fn router_rejects_empty_targets() {
        let cfg = RouterConfig {
            targets: Vec::new(),
            ..RouterConfig::default()
        };
        let err = LlmRouter::new(
            cfg,
            ProviderClients::default(),
            KvSlotPool::new(4),
            TokenBudget::new(4096),
        );
        assert!(err.is_err());
    }
}
