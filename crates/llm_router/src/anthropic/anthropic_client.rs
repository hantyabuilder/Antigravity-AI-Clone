//! Anthropic Messages API client supporting prompt caching and normalized usage metrics.

use std::time::Duration;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::budget::token_budget::TokenUsage;
use crate::error::{LlmRouterError, Result};
use crate::router::router::{CompletionRequest, CompletionResponse, ModelRole, ProviderKind};

/// Default Anthropic API version header value.
pub const DEFAULT_ANTHROPIC_VERSION: &str = "2023-06-01";

/// Connection and caching configuration for [`AnthropicClient`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnthropicConfig {
    pub base_url: String,
    pub api_key: String,
    pub api_version: String,
    pub default_model: String,
    pub enable_prompt_cache: bool,
    pub request_timeout_secs: u64,
}

impl AnthropicConfig {
    /// Creates a configuration from an API key and model identifier.
    #[must_use]
    pub fn new(api_key: impl Into<String>, default_model: impl Into<String>) -> Self {
        Self {
            base_url: "https://api.anthropic.com".to_owned(),
            api_key: api_key.into(),
            api_version: DEFAULT_ANTHROPIC_VERSION.to_owned(),
            default_model: default_model.into(),
            enable_prompt_cache: true,
            request_timeout_secs: 120,
        }
    }
}

#[derive(Debug, Serialize)]
struct CacheControl {
    #[serde(rename = "type")]
    kind: &'static str,
}

#[derive(Debug, Serialize)]
struct SystemBlock {
    #[serde(rename = "type")]
    kind: &'static str,
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    cache_control: Option<CacheControl>,
}

#[derive(Debug, Serialize)]
struct WireMessage {
    role: &'static str,
    content: String,
}

#[derive(Debug, Serialize)]
struct MessagesPayload {
    model: String,
    max_tokens: u32,
    temperature: f32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    system: Vec<SystemBlock>,
    messages: Vec<WireMessage>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    stop_sequences: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct ContentBlock {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    text: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UsagePayload {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
    #[serde(default)]
    cache_read_input_tokens: u64,
}

#[derive(Debug, Deserialize)]
struct MessagesResponse {
    model: String,
    content: Vec<ContentBlock>,
    #[serde(default)]
    stop_reason: Option<String>,
    usage: UsagePayload,
}

/// Async HTTP client targeting Anthropic's `/v1/messages` endpoint.
#[derive(Debug, Clone)]
pub struct AnthropicClient {
    config: AnthropicConfig,
    http: Client,
}

impl AnthropicClient {
    /// Validates credentials and constructs a reusable client.
    pub fn new(config: AnthropicConfig) -> Result<Self> {
        if config.api_key.trim().is_empty() {
            return Err(LlmRouterError::InvalidState(
                "Anthropic api_key cannot be empty".to_owned(),
            ));
        }
        let http = Client::builder()
            .timeout(Duration::from_secs(config.request_timeout_secs.max(1)))
            .build()?;
        Ok(Self {
            config: AnthropicConfig {
                base_url: config.base_url.trim_end_matches('/').to_owned(),
                ..config
            },
            http,
        })
    }

    /// Translates a normalized [`CompletionRequest`] into Anthropic's wire payload.
    #[must_use]
    pub fn build_payload(&self, request: &CompletionRequest, model: &str) -> serde_json::Value {
        let mut system_blocks = Vec::new();
        let mut messages = Vec::new();

        for msg in &request.messages {
            if msg.role == ModelRole::System {
                system_blocks.push(SystemBlock {
                    kind: "text",
                    text: msg.content.clone(),
                    cache_control: self
                        .config
                        .enable_prompt_cache
                        .then_some(CacheControl { kind: "ephemeral" }),
                });
            } else {
                let role = match msg.role {
                    ModelRole::Assistant => "assistant",
                    ModelRole::System | ModelRole::User | ModelRole::Tool => "user",
                };
                messages.push(WireMessage {
                    role,
                    content: msg.content.clone(),
                });
            }
        }

        let payload = MessagesPayload {
            model: model.to_owned(),
            max_tokens: request.max_tokens.max(1),
            temperature: request.temperature,
            system: system_blocks,
            messages,
            stop_sequences: request.stop.clone(),
        };
        serde_json::to_value(payload).unwrap_or(serde_json::Value::Null)
    }

    /// Sends a completion request to `/v1/messages` and normalizes the response.
    pub async fn complete(
        &self,
        request: &CompletionRequest,
        model_override: Option<&str>,
    ) -> Result<CompletionResponse> {
        let model = model_override.unwrap_or(&self.config.default_model);
        let url = format!("{}/v1/messages", self.config.base_url);
        let payload = self.build_payload(request, model);

        debug!(target: "llm_router", %url, %model, "posting Anthropic messages request");
        let response = self
            .http
            .post(&url)
            .header("x-api-key", &self.config.api_key)
            .header("anthropic-version", &self.config.api_version)
            .json(&payload)
            .send()
            .await?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(LlmRouterError::ProviderStatus {
                provider: "anthropic".to_owned(),
                status: status.as_u16(),
                body,
            });
        }

        let parsed: MessagesResponse = response.json().await?;
        let text = parsed
            .content
            .into_iter()
            .filter(|b| b.kind == "text")
            .filter_map(|b| b.text)
            .collect::<Vec<_>>()
            .join("");

        Ok(CompletionResponse {
            provider: ProviderKind::Anthropic,
            model: parsed.model,
            text,
            stop_reason: parsed.stop_reason.unwrap_or_else(|| "end_turn".to_owned()),
            usage: TokenUsage {
                prompt_tokens: parsed.usage.input_tokens,
                completion_tokens: parsed.usage.output_tokens,
                cached_tokens: parsed.usage.cache_read_input_tokens,
            },
            slot_id: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::router::router::ModelMessage;

    #[test]
    fn separates_system_blocks_with_ephemeral_cache_control() -> Result<()> {
        let client = AnthropicClient::new(AnthropicConfig::new("test-key", "claude-sonnet"))?;
        let req = CompletionRequest {
            session_key: "s1".to_owned(),
            messages: vec![
                ModelMessage::system("Follow workspace rules."),
                ModelMessage::user("Refactor sum_tree."),
            ],
            max_tokens: 512,
            temperature: 0.0,
            output_schema: None,
            stop: Vec::new(),
            prefer_local: false,
        };
        let payload = client.build_payload(&req, "claude-sonnet");
        assert_eq!(payload["system"][0]["cache_control"]["type"], "ephemeral");
        assert_eq!(payload["messages"].as_array().map(Vec::len), Some(1));
        Ok(())
    }
}
