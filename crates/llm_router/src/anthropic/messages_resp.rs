//! Module `llm_router::anthropic::messages_resp`.
//!
//! Domain responsibility: typed response decoder for Anthropic `/v1/messages`,
//! separating visible text, extended thinking blocks, tool_use calls, and
//! prompt-cache token telemetry.

use crate::budget::token_budget::TokenUsage;
use crate::error::{LlmRouterError, Result};
use crate::router::router::{CompletionResponse, ProviderKind};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Normalized termination reason returned by Anthropic `/v1/messages`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnthropicStopReason {
    EndTurn,
    MaxTokens,
    StopSequence,
    ToolUse,
    PauseTurn,
    Refusal,
    #[serde(untagged)]
    Other(String),
}

impl AnthropicStopReason {
    /// Canonical lowercase wire label.
    #[must_use]
    pub fn as_str(&self) -> &str {
        match self {
            Self::EndTurn => "end_turn",
            Self::MaxTokens => "max_tokens",
            Self::StopSequence => "stop_sequence",
            Self::ToolUse => "tool_use",
            Self::PauseTurn => "pause_turn",
            Self::Refusal => "refusal",
            Self::Other(val) => val.as_str(),
        }
    }
}

/// Extracted tool invocation emitted by Claude.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnthropicToolCall {
    pub id: String,
    pub name: String,
    pub input: serde_json::Value,
}

/// Structured content block inside an Anthropic response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AnthropicResponseBlock {
    Text {
        text: String,
    },
    Thinking {
        thinking: String,
        #[serde(default)]
        signature: String,
    },
    RedactedThinking {
        data: String,
    },
    ToolUse {
        id: String,
        name: String,
        input: serde_json::Value,
    },
    #[serde(other)]
    Unsupported,
}

/// Token and prompt-cache usage metrics from Anthropic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AnthropicUsage {
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
    #[serde(default)]
    pub cache_creation_input_tokens: u64,
    #[serde(default)]
    pub cache_read_input_tokens: u64,
}

impl AnthropicUsage {
    /// Converts Anthropic counters into [`TokenUsage`].
    #[must_use]
    pub fn to_token_usage(&self) -> TokenUsage {
        TokenUsage {
            prompt_tokens: self.input_tokens,
            completion_tokens: self.output_tokens,
            cached_tokens: self.cache_read_input_tokens,
        }
    }
}

/// Wire payload decoded from `POST /v1/messages`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MessagesResp {
    pub id: String,
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    pub role: String,
    pub model: String,
    #[serde(default)]
    pub content: Vec<AnthropicResponseBlock>,
    #[serde(default)]
    pub stop_reason: Option<AnthropicStopReason>,
    #[serde(default)]
    pub stop_sequence: Option<String>,
    #[serde(default)]
    pub usage: AnthropicUsage,
}

impl MessagesResp {
    /// Parses an Anthropic Messages JSON payload.
    pub fn parse_json(raw: &str) -> Result<Self> {
        let parsed: Self = serde_json::from_str(raw)?;
        if parsed.model.trim().is_empty() {
            return Err(LlmRouterError::Protocol(
                "Anthropic response missing model identifier".to_owned(),
            ));
        }
        debug!(
            target: "llm_router",
            id = %parsed.id,
            model = %parsed.model,
            blocks = parsed.content.len(),
            "decoded Anthropic MessagesResp"
        );
        Ok(parsed)
    }

    /// Concatenates all visible `text` content blocks in order.
    #[must_use]
    pub fn combined_text(&self) -> String {
        let mut out = String::new();
        for block in &self.content {
            if let AnthropicResponseBlock::Text { text } = block {
                out.push_str(text);
            }
        }
        out
    }

    /// Concatenates visible `thinking` blocks for audit or artifact display.
    #[must_use]
    pub fn combined_thinking(&self) -> String {
        let mut out = String::new();
        for block in &self.content {
            if let AnthropicResponseBlock::Thinking { thinking, .. } = block {
                if !out.is_empty() {
                    out.push('\n');
                }
                out.push_str(thinking);
            }
        }
        out
    }

    /// Extracts every `tool_use` block emitted in this turn.
    #[must_use]
    pub fn tool_calls(&self) -> Vec<AnthropicToolCall> {
        self.content
            .iter()
            .filter_map(|block| match block {
                AnthropicResponseBlock::ToolUse { id, name, input } => Some(AnthropicToolCall {
                    id: id.clone(),
                    name: name.clone(),
                    input: input.clone(),
                }),
                _ => None,
            })
            .collect()
    }

    /// Converts this response into the router's provider-agnostic [`CompletionResponse`].
    pub fn to_completion_response(&self) -> Result<CompletionResponse> {
        if let Some(AnthropicStopReason::Refusal) = &self.stop_reason {
            return Err(LlmRouterError::Protocol(
                "Anthropic refused request due to safety policy".to_owned(),
            ));
        }
        let stop_reason = self
            .stop_reason
            .as_ref()
            .map_or_else(|| "end_turn".to_owned(), |r| r.as_str().to_owned());

        Ok(CompletionResponse {
            provider: ProviderKind::Anthropic,
            model: self.model.clone(),
            text: self.combined_text(),
            stop_reason,
            usage: self.usage.to_token_usage(),
            slot_id: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_thinking_text_tool_calls_and_cache_usage() -> Result<()> {
        let raw = r#"{
            "id": "msg_01",
            "type": "message",
            "role": "assistant",
            "model": "claude-sonnet-4",
            "stop_reason": "tool_use",
            "content": [
                { "type": "thinking", "thinking": "Inspect rope chunk.", "signature": "sig1" },
                { "type": "text", "text": "Checking file now." },
                { "type": "tool_use", "id": "tu_1", "name": "read_file", "input": { "path": "src/lib.rs" } }
            ],
            "usage": {
                "input_tokens": 1200,
                "output_tokens": 85,
                "cache_creation_input_tokens": 400,
                "cache_read_input_tokens": 900
            }
        }"#;

        let resp = MessagesResp::parse_json(raw)?;
        assert_eq!(resp.combined_thinking(), "Inspect rope chunk.");
        assert_eq!(resp.combined_text(), "Checking file now.");
        assert_eq!(resp.tool_calls().len(), 1);
        assert_eq!(resp.tool_calls()[0].name, "read_file");

        let normalized = resp.to_completion_response()?;
        assert_eq!(normalized.stop_reason, "tool_use");
        assert_eq!(normalized.usage.cached_tokens, 900);
        Ok(())
    }

    #[test]
    fn rejects_refusal_on_normalization() -> Result<()> {
        let raw = r#"{
            "id": "msg_02",
            "model": "claude-sonnet-4",
            "stop_reason": "refusal",
            "content": [],
            "usage": {}
        }"#;
        let resp = MessagesResp::parse_json(raw)?;
        assert!(resp.to_completion_response().is_err());
        Ok(())
    }
}
