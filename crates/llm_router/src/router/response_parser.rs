//! Module `llm_router::router::response_parser`.
//!
//! Domain responsibility: normalizing raw provider payloads (Anthropic Messages,
//! OpenAI Responses, Gemini, `llama.cpp`) into unified [`CompletionResponse`]
//! summaries with finish-reason classification and token usage validation.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::budget::token_budget::TokenUsage;
use crate::error::{LlmRouterError, Result};
use crate::router::router::{CompletionResponse, ProviderKind};

/// Normalized stop/finish reason extracted across inference providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NormalizedFinishReason {
    #[default]
    Stop,
    Length,
    ToolUse,
    ContentFilter,
    Unknown,
}

impl NormalizedFinishReason {
    /// Parses provider-specific stop reason strings (`end_turn`, `stop`, `STOP`, `max_tokens`, etc.).
    #[must_use]
    pub fn from_wire(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "stop" | "end_turn" | "eos" => Self::Stop,
            "length" | "max_tokens" | "max_output_tokens" => Self::Length,
            "tool_use" | "tool_calls" | "function_call" => Self::ToolUse,
            "content_filter" | "safety" | "recitation" => Self::ContentFilter,
            _ => Self::Unknown,
        }
    }
}

/// Parses a generic JSON provider response envelope into [`CompletionResponse`].
pub fn parse_normalized_json_response(
    provider: ProviderKind,
    fallback_model: &str,
    payload: &Value,
    latency_ms: u64,
) -> Result<(CompletionResponse, NormalizedFinishReason)> {
    let model = payload
        .get("model")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(fallback_model)
        .to_owned();

    let text = extract_text_content(payload).ok_or_else(|| {
        LlmRouterError::Protocol("provider JSON payload missing assistant text content".to_owned())
    })?;

    let finish_raw = payload
        .get("stop_reason")
        .or_else(|| payload.get("finish_reason"))
        .and_then(Value::as_str)
        .unwrap_or("stop");

    let usage = extract_usage(payload);

    let response = CompletionResponse {
        provider,
        model,
        text,
        usage,
        latency_ms,
    };

    Ok((response, NormalizedFinishReason::from_wire(finish_raw)))
}

fn extract_text_content(payload: &Value) -> Option<String> {
    if let Some(output_text) = payload.get("output_text").and_then(Value::as_str) {
        return Some(output_text.to_owned());
    }
    if let Some(content) = payload.get("content").and_then(Value::as_str) {
        return Some(content.to_owned());
    }
    if let Some(arr) = payload.get("content").and_then(Value::as_array) {
        let mut combined = String::new();
        for item in arr {
            if item.get("type").and_then(Value::as_str) == Some("text") {
                if let Some(txt) = item.get("text").and_then(Value::as_str) {
                    combined.push_str(txt);
                }
            }
        }
        if !combined.is_empty() {
            return Some(combined);
        }
    }
    None
}

fn extract_usage(payload: &Value) -> TokenUsage {
    let usage_obj = payload.get("usage");
    let prompt_tokens = usage_obj
        .and_then(|u| u.get("input_tokens").or_else(|| u.get("prompt_tokens")))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let completion_tokens = usage_obj
        .and_then(|u| u.get("output_tokens").or_else(|| u.get("completion_tokens")))
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let cached_tokens = usage_obj
        .and_then(|u| u.get("cache_read_input_tokens").or_else(|| u.get("cached_tokens")))
        .and_then(Value::as_u64)
        .unwrap_or(0);

    TokenUsage {
        prompt_tokens,
        completion_tokens,
        cached_tokens,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_anthropic_style_blocks_and_usage() {
        let body = json!({
            "model": "claude-sonnet-4-6",
            "stop_reason": "end_turn",
            "content": [{ "type": "text", "text": "Compiled cleanly." }],
            "usage": { "input_tokens": 120, "output_tokens": 14, "cache_read_input_tokens": 80 }
        });
        let parsed = parse_normalized_json_response(ProviderKind::Anthropic, "fallback", &body, 210).ok();
        assert!(parsed.is_some());
        if let Some((resp, reason)) = parsed {
            assert_eq!(resp.text, "Compiled cleanly.");
            assert_eq!(resp.usage.prompt_tokens, 120);
            assert_eq!(resp.usage.cached_tokens, 80);
            assert_eq!(reason, NormalizedFinishReason::Stop);
        }
    }
}
