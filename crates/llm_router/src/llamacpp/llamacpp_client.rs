//! Local `llama.cpp` server HTTP/SSE client supporting GBNF grammars and `id_slot` affinity.

use std::time::Duration;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::budget::token_budget::TokenUsage;
use crate::error::{LlmRouterError, Result};
use crate::llamacpp::gbnf_compiler::GbnfCompiler;
use crate::router::router::CompletionRequest;
use crate::streaming::event_stream::{EventStreamSender, StreamEvent};

/// Connection and sampling defaults for a local `llama-server` instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LlamaCppConfig {
    pub base_url: String,
    pub request_timeout_secs: u64,
    pub cache_prompt: bool,
    pub api_key: Option<String>,
}

impl Default for LlamaCppConfig {
    fn default() -> Self {
        Self {
            base_url: "http://127.0.0.1:8080".to_owned(),
            request_timeout_secs: 120,
            cache_prompt: true,
            api_key: None,
        }
    }
}

/// Request body serialized to `llama-server`'s `/completion` endpoint.
#[derive(Debug, Clone, Serialize)]
pub struct LlamaCppPayload {
    pub prompt: String,
    pub n_predict: u32,
    pub temperature: f32,
    pub id_slot: u32,
    pub cache_prompt: bool,
    pub stream: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stop: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grammar: Option<String>,
}

/// Timing breakdown returned by `llama.cpp` when available.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct LlamaCppTimings {
    pub prompt_ms: Option<f64>,
    pub predicted_ms: Option<f64>,
    pub predicted_per_second: Option<f64>,
}

/// Parsed response returned from `/completion`.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct LlamaCppResponse {
    pub content: String,
    #[serde(default)]
    pub tokens_evaluated: u32,
    #[serde(default)]
    pub tokens_predicted: u32,
    #[serde(default)]
    pub tokens_cached: Option<u32>,
    #[serde(default)]
    pub stop_type: Option<String>,
    #[serde(default)]
    pub timings: Option<LlamaCppTimings>,
}

#[derive(Debug, Deserialize)]
struct SseCompletionChunk {
    #[serde(default)]
    content: String,
    #[serde(default)]
    stop: bool,
    #[serde(default)]
    tokens_evaluated: u32,
    #[serde(default)]
    tokens_predicted: u32,
    #[serde(default)]
    tokens_cached: u32,
}

/// Reusable async client targeting a local `llama.cpp` HTTP server.
#[derive(Debug, Clone)]
pub struct LlamaCppClient {
    config: LlamaCppConfig,
    http: Client,
}

impl LlamaCppClient {
    /// Constructs a new client and configures HTTP connection timeouts.
    pub fn new(config: LlamaCppConfig) -> Result<Self> {
        let trimmed = config.base_url.trim_end_matches('/').to_owned();
        if trimmed.is_empty() {
            return Err(LlmRouterError::InvalidState(
                "llama.cpp base_url cannot be empty".to_owned(),
            ));
        }

        let http = Client::builder()
            .timeout(Duration::from_secs(config.request_timeout_secs.max(1)))
            .build()?;

        Ok(Self {
            config: LlamaCppConfig {
                base_url: trimmed,
                ..config
            },
            http,
        })
    }

    /// Compiles a normalized request into a `llama.cpp` payload with slot affinity and GBNF grammar.
    pub fn build_payload(
        &self,
        request: &CompletionRequest,
        slot_id: u32,
        stream: bool,
    ) -> Result<LlamaCppPayload> {
        let grammar = match &request.output_schema {
            Some(schema) => Some(GbnfCompiler::compile_schema(schema)?.into_source()),
            None => None,
        };

        Ok(LlamaCppPayload {
            prompt: request.format_prompt(),
            n_predict: request.max_tokens,
            temperature: request.temperature,
            id_slot: slot_id,
            cache_prompt: self.config.cache_prompt,
            stream,
            stop: request.stop.clone(),
            grammar,
        })
    }

    /// Executes a non-streaming completion against `/completion`.
    pub async fn complete(
        &self,
        request: &CompletionRequest,
        slot_id: u32,
    ) -> Result<LlamaCppResponse> {
        let payload = self.build_payload(request, slot_id, false)?;
        let url = format!("{}/completion", self.config.base_url);

        let mut builder = self.http.post(&url).json(&payload);
        if let Some(key) = &self.config.api_key {
            builder = builder.bearer_auth(key);
        }

        debug!(target: "llm_router", %url, slot_id, has_grammar = payload.grammar.is_some(), "posting llama.cpp completion");
        let response = builder.send().await?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(LlmRouterError::ProviderStatus {
                provider: "llama.cpp".to_owned(),
                status: status.as_u16(),
                body,
            });
        }

        let parsed: LlamaCppResponse = response.json().await?;
        Ok(parsed)
    }

    /// Streams SSE chunks from `/completion` and emits normalized [`StreamEvent`] updates.
    pub async fn stream_completion(
        &self,
        request: &CompletionRequest,
        slot_id: u32,
        sender: &EventStreamSender,
    ) -> Result<TokenUsage> {
        let payload = self.build_payload(request, slot_id, true)?;
        let url = format!("{}/completion", self.config.base_url);

        let mut builder = self.http.post(&url).json(&payload);
        if let Some(key) = &self.config.api_key {
            builder = builder.bearer_auth(key);
        }

        let mut response = builder.send().await?;
        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(LlmRouterError::ProviderStatus {
                provider: "llama.cpp".to_owned(),
                status: status.as_u16(),
                body,
            });
        }

        let mut line_buffer = String::new();
        let mut usage = TokenUsage::default();

        while let Some(bytes) = response.chunk().await? {
            let chunk_str = std::str::from_utf8(&bytes).map_err(|err| {
                LlmRouterError::Protocol(format!("invalid UTF-8 in llama.cpp SSE stream: {err}"))
            })?;
            line_buffer.push_str(chunk_str);

            while let Some(pos) = line_buffer.find('\n') {
                let line = line_buffer[..pos].trim().to_owned();
                line_buffer.drain(..=pos);

                let Some(data) = line.strip_prefix("data:") else {
                    continue;
                };
                let json_str = data.trim();
                if json_str.is_empty() || json_str == "[DONE]" {
                    continue;
                }

                let parsed: SseCompletionChunk = serde_json::from_str(json_str)?;
                if !parsed.content.is_empty() {
                    sender
                        .send(Ok(StreamEvent::TextDelta(parsed.content)))
                        .await
                        .map_err(|_| {
                            LlmRouterError::StreamClosed("stream receiver dropped".to_owned())
                        })?;
                }

                if parsed.stop {
                    usage = TokenUsage {
                        prompt_tokens: u64::from(parsed.tokens_evaluated),
                        completion_tokens: u64::from(parsed.tokens_predicted),
                        cached_tokens: u64::from(parsed.tokens_cached),
                    };
                }
            }
        }

        Ok(usage)
    }

    /// Probes `/health` to determine whether the local `llama.cpp` server is ready.
    pub async fn health_check(&self) -> Result<bool> {
        let url = format!("{}/health", self.config.base_url);
        let response = self.http.get(&url).send().await?;
        Ok(response.status().is_success())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::router::router::ModelMessage;

    #[test]
    fn payload_includes_slot_and_compiled_grammar() -> Result<()> {
        let client = LlamaCppClient::new(LlamaCppConfig::default())?;
        let schema = serde_json::json!({
            "type": "object",
            "properties": {
                "patch": { "type": "string" }
            },
            "required": ["patch"]
        });
        let req = CompletionRequest {
            session_key: "coder-1".to_owned(),
            messages: vec![ModelMessage::user("Return JSON patch.")],
            max_tokens: 256,
            temperature: 0.0,
            output_schema: Some(schema),
            stop: vec!["<|im_end|>".to_owned()],
            prefer_local: true,
        };
        let payload = client.build_payload(&req, 3, false)?;
        assert_eq!(payload.id_slot, 3);
        assert!(payload.cache_prompt);
        assert!(payload.grammar.as_deref().unwrap_or_default().contains("root ::="));
        Ok(())
    }
}
