//! Gemini `generateContent` REST client supporting structured schemas and thought filtering.

use std::time::Duration;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::budget::token_budget::TokenUsage;
use crate::error::{LlmRouterError, Result};
use crate::router::router::{CompletionRequest, CompletionResponse, ModelRole, ProviderKind};

/// Connection and model defaults for [`GeminiClient`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeminiConfig {
    pub base_url: String,
    pub api_key: String,
    pub default_model: String,
    pub request_timeout_secs: u64,
}

impl GeminiConfig {
    /// Creates a Gemini client configuration targeting the public Generative Language API.
    #[must_use]
    pub fn new(api_key: impl Into<String>, default_model: impl Into<String>) -> Self {
        Self {
            base_url: "https://generativelanguage.googleapis.com".to_owned(),
            api_key: api_key.into(),
            default_model: default_model.into(),
            request_timeout_secs: 120,
        }
    }
}

#[derive(Debug, Deserialize)]
struct GeminiPart {
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    thought: bool,
}

#[derive(Debug, Deserialize)]
struct GeminiContent {
    #[serde(default)]
    parts: Vec<GeminiPart>,
}

#[derive(Debug, Deserialize)]
struct GeminiCandidate {
    #[serde(default)]
    content: Option<GeminiContent>,
    #[serde(default, rename = "finishReason")]
    finish_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GeminiUsageMetadata {
    #[serde(default, rename = "promptTokenCount")]
    prompt_token_count: u64,
    #[serde(default, rename = "candidatesTokenCount")]
    candidates_token_count: u64,
    #[serde(default, rename = "cachedContentTokenCount")]
    cached_content_token_count: u64,
}

#[derive(Debug, Deserialize)]
struct GenerateContentResponse {
    #[serde(default)]
    candidates: Vec<GeminiCandidate>,
    #[serde(default, rename = "usageMetadata")]
    usage_metadata: Option<GeminiUsageMetadata>,
}

/// Async client calling Gemini's `v1beta/models/{model}:generateContent` endpoint.
#[derive(Debug, Clone)]
pub struct GeminiClient {
    config: GeminiConfig,
    http: Client,
}

impl GeminiClient {
    /// Validates credentials and constructs a reusable Gemini client.
    pub fn new(config: GeminiConfig) -> Result<Self> {
        if config.api_key.trim().is_empty() {
            return Err(LlmRouterError::InvalidState(
                "Gemini api_key cannot be empty".to_owned(),
            ));
        }
        let http = Client::builder()
            .timeout(Duration::from_secs(config.request_timeout_secs.max(1)))
            .build()?;
        Ok(Self {
            config: GeminiConfig {
                base_url: config.base_url.trim_end_matches('/').to_owned(),
                ..config
            },
            http,
        })
    }

    /// Translates a normalized [`CompletionRequest`] into Gemini's JSON request body.
    #[must_use]
    pub fn build_payload(&self, request: &CompletionRequest) -> serde_json::Value {
        let mut system_texts = Vec::new();
        let mut contents = Vec::new();

        for msg in &request.messages {
            if msg.role == ModelRole::System {
                system_texts.push(msg.content.as_str());
                continue;
            }
            let role = match msg.role {
                ModelRole::Assistant => "model",
                ModelRole::System | ModelRole::User | ModelRole::Tool => "user",
            };
            contents.push(serde_json::json!({
                "role": role,
                "parts": [{ "text": msg.content }]
            }));
        }

        let mut gen_config = serde_json::json!({
            "maxOutputTokens": request.max_tokens.max(1),
            "temperature": request.temperature,
        });
        if !request.stop.is_empty() {
            gen_config["stopSequences"] = serde_json::json!(request.stop);
        }
        if let Some(schema) = &request.output_schema {
            gen_config["responseMimeType"] = serde_json::json!("application/json");
            gen_config["responseSchema"] = schema.clone();
        }

        let mut payload = serde_json::json!({
            "contents": contents,
            "generationConfig": gen_config,
        });
        if !system_texts.is_empty() {
            payload["systemInstruction"] = serde_json::json!({
                "parts": [{ "text": system_texts.join("\n\n") }]
            });
        }
        payload
    }

    /// Sends a completion request to Gemini and returns a normalized [`CompletionResponse`].
    pub async fn complete(
        &self,
        request: &CompletionRequest,
        model_override: Option<&str>,
    ) -> Result<CompletionResponse> {
        let model = model_override.unwrap_or(&self.config.default_model);
        let url = format!(
            "{}/v1beta/models/{model}:generateContent",
            self.config.base_url
        );
        let payload = self.build_payload(request);

        debug!(target: "llm_router", %url, %model, "posting Gemini generateContent request");
        let response = self
            .http
            .post(&url)
            .header("x-goog-api-key", &self.config.api_key)
            .json(&payload)
            .send()
            .await?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(LlmRouterError::ProviderStatus {
                provider: "gemini".to_owned(),
                status: status.as_u16(),
                body,
            });
        }

        let parsed: GenerateContentResponse = response.json().await?;
        let candidate = parsed.candidates.into_iter().next();
        let (text, stop_reason) = match candidate {
            Some(cand) => {
                let text = cand
                    .content
                    .map(|c| {
                        c.parts
                            .into_iter()
                            .filter(|p| !p.thought)
                            .filter_map(|p| p.text)
                            .collect::<Vec<_>>()
                            .join("")
                    })
                    .unwrap_or_default();
                let reason = cand.finish_reason.unwrap_or_else(|| "STOP".to_owned());
                (text, reason)
            }
            None => (String::new(), "STOP".to_owned()),
        };

        let usage = parsed
            .usage_metadata
            .map_or_else(TokenUsage::default, |u| TokenUsage {
                prompt_tokens: u.prompt_token_count,
                completion_tokens: u.candidates_token_count,
                cached_tokens: u.cached_content_token_count,
            });

        Ok(CompletionResponse {
            provider: ProviderKind::Gemini,
            model: model.to_owned(),
            text,
            stop_reason,
            usage,
            slot_id: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::router::router::ModelMessage;

    #[test]
    fn maps_system_instruction_and_response_schema() -> Result<()> {
        let client = GeminiClient::new(GeminiConfig::new("test-key", "gemini-2.5-pro"))?;
        let req = CompletionRequest {
            session_key: "g1".to_owned(),
            messages: vec![
                ModelMessage::system("Strict Rust 2024."),
                ModelMessage::user("Generate plan."),
            ],
            max_tokens: 1024,
            temperature: 0.0,
            output_schema: Some(serde_json::json!({ "type": "OBJECT" })),
            stop: Vec::new(),
            prefer_local: false,
        };
        let payload = client.build_payload(&req);
        assert_eq!(payload["systemInstruction"]["parts"][0]["text"], "Strict Rust 2024.");
        assert_eq!(payload["generationConfig"]["responseMimeType"], "application/json");
        assert_eq!(payload["contents"][0]["role"], "user");
        Ok(())
    }
}
