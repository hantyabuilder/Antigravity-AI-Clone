//! OpenAI Responses API client supporting structured JSON Schema outputs.

use std::time::Duration;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::budget::token_budget::TokenUsage;
use crate::error::{LlmRouterError, Result};
use crate::router::router::{CompletionRequest, CompletionResponse, ModelRole, ProviderKind};

/// Connection and model settings for [`OpenAiClient`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenAiConfig {
    pub base_url: String,
    pub api_key: String,
    pub default_model: String,
    pub organization: Option<String>,
    pub reasoning_effort: Option<String>,
    pub request_timeout_secs: u64,
}

impl OpenAiConfig {
    /// Creates an OpenAI configuration using the default API endpoint.
    #[must_use]
    pub fn new(api_key: impl Into<String>, default_model: impl Into<String>) -> Self {
        Self {
            base_url: "https://api.openai.com".to_owned(),
            api_key: api_key.into(),
            default_model: default_model.into(),
            organization: None,
            reasoning_effort: None,
            request_timeout_secs: 120,
        }
    }
}

#[derive(Debug, Deserialize)]
struct OutputPart {
    #[serde(rename = "type")]
    kind: String,
    #[serde(default)]
    text: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OutputItem {
    #[serde(default)]
    content: Vec<OutputPart>,
}

#[derive(Debug, Deserialize)]
struct InputTokenDetails {
    #[serde(default)]
    cached_tokens: u64,
}

#[derive(Debug, Deserialize)]
struct UsagePayload {
    #[serde(default)]
    input_tokens: u64,
    #[serde(default)]
    output_tokens: u64,
    #[serde(default)]
    input_tokens_details: Option<InputTokenDetails>,
}

#[derive(Debug, Deserialize)]
struct ResponsesWireResponse {
    model: String,
    #[serde(default)]
    output: Vec<OutputItem>,
    #[serde(default)]
    status: Option<String>,
    usage: UsagePayload,
}

/// Async client targeting OpenAI's `/v1/responses` endpoint.
#[derive(Debug, Clone)]
pub struct OpenAiClient {
    config: OpenAiConfig,
    http: Client,
}

impl OpenAiClient {
    /// Constructs a new client after validating the API key.
    pub fn new(config: OpenAiConfig) -> Result<Self> {
        if config.api_key.trim().is_empty() {
            return Err(LlmRouterError::InvalidState(
                "OpenAI api_key cannot be empty".to_owned(),
            ));
        }
        let http = Client::builder()
            .timeout(Duration::from_secs(config.request_timeout_secs.max(1)))
            .build()?;
        Ok(Self {
            config: OpenAiConfig {
                base_url: config.base_url.trim_end_matches('/').to_owned(),
                ..config
            },
            http,
        })
    }

    /// Translates a normalized [`CompletionRequest`] into an OpenAI Responses API JSON body.
    #[must_use]
    pub fn build_payload(&self, request: &CompletionRequest, model: &str) -> serde_json::Value {
        let input: Vec<serde_json::Value> = request
            .messages
            .iter()
            .map(|msg| {
                let role = match msg.role {
                    ModelRole::System => "system",
                    ModelRole::User => "user",
                    ModelRole::Assistant => "assistant",
                    ModelRole::Tool => "user",
                };
                serde_json::json!({
                    "role": role,
                    "content": msg.content
                })
            })
            .collect();

        let mut body = serde_json::json!({
            "model": model,
            "input": input,
            "max_output_tokens": request.max_tokens.max(1),
            "temperature": request.temperature,
        });

        if let Some(schema) = &request.output_schema {
            body["text"] = serde_json::json!({
                "format": {
                    "type": "json_schema",
                    "name": "antigravity_output",
                    "strict": true,
                    "schema": schema
                }
            });
        }
        if let Some(effort) = &self.config.reasoning_effort {
            body["reasoning"] = serde_json::json!({ "effort": effort });
        }
        body
    }

    /// Executes a non-streaming completion against `/v1/responses`.
    pub async fn complete(
        &self,
        request: &CompletionRequest,
        model_override: Option<&str>,
    ) -> Result<CompletionResponse> {
        let model = model_override.unwrap_or(&self.config.default_model);
        let url = format!("{}/v1/responses", self.config.base_url);
        let payload = self.build_payload(request, model);

        let mut req_builder = self.http.post(&url).bearer_auth(&self.config.api_key).json(&payload);
        if let Some(org) = &self.config.organization {
            req_builder = req_builder.header("OpenAI-Organization", org);
        }

        debug!(target: "llm_router", %url, %model, "posting OpenAI responses request");
        let response = req_builder.send().await?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(LlmRouterError::ProviderStatus {
                provider: "openai".to_owned(),
                status: status.as_u16(),
                body,
            });
        }

        let parsed: ResponsesWireResponse = response.json().await?;
        let text = parsed
            .output
            .into_iter()
            .flat_map(|item| item.content)
            .filter(|part| part.kind == "output_text")
            .filter_map(|part| part.text)
            .collect::<Vec<_>>()
            .join("");

        let cached_tokens = parsed
            .usage
            .input_tokens_details
            .map_or(0, |details| details.cached_tokens);

        Ok(CompletionResponse {
            provider: ProviderKind::OpenAi,
            model: parsed.model,
            text,
            stop_reason: parsed.status.unwrap_or_else(|| "completed".to_owned()),
            usage: TokenUsage {
                prompt_tokens: parsed.usage.input_tokens,
                completion_tokens: parsed.usage.output_tokens,
                cached_tokens,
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
    fn attaches_structured_json_schema_and_reasoning_effort() -> Result<()> {
        let mut cfg = OpenAiConfig::new("test-key", "gpt-5");
        cfg.reasoning_effort = Some("medium".to_owned());
        let client = OpenAiClient::new(cfg)?;
        let req = CompletionRequest {
            session_key: "o1".to_owned(),
            messages: vec![ModelMessage::user("Emit JSON diff.")],
            max_tokens: 256,
            temperature: 0.0,
            output_schema: Some(serde_json::json!({ "type": "object" })),
            stop: Vec::new(),
            prefer_local: false,
        };
        let payload = client.build_payload(&req, "gpt-5");
        assert_eq!(payload["text"]["format"]["type"], "json_schema");
        assert_eq!(payload["reasoning"]["effort"], "medium");
        Ok(())
    }
}
