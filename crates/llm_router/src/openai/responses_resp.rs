//! Module `llm_router::openai::responses_resp`.
//!
//! Domain responsibility: typed response decoder for OpenAI `/v1/responses`,
//! extracting output text, function calls, reasoning summaries, refusals,
//! and cached/reasoning token accounting.

use crate::budget::token_budget::TokenUsage;
use crate::error::{LlmRouterError, Result};
use crate::router::router::{CompletionResponse, ProviderKind};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Extracted function tool call emitted by OpenAI Responses API.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResponsesFunctionCall {
    pub id: String,
    pub call_id: String,
    pub name: String,
    pub arguments: String,
}

/// Summary text part inside a reasoning output item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReasoningSummaryPart {
    #[serde(rename = "type")]
    pub kind: String,
    #[serde(default)]
    pub text: String,
}

/// Content part within an assistant `message` item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ResponsesOutputPart {
    OutputText {
        text: String,
        #[serde(default)]
        annotations: Vec<serde_json::Value>,
    },
    Refusal {
        refusal: String,
    },
    #[serde(other)]
    Other,
}

/// Heterogeneous item in the OpenAI `output` list.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ResponsesOutputItem {
    Message {
        #[serde(default)]
        id: String,
        #[serde(default)]
        status: String,
        #[serde(default)]
        role: String,
        #[serde(default)]
        content: Vec<ResponsesOutputPart>,
    },
    FunctionCall {
        #[serde(default)]
        id: String,
        call_id: String,
        name: String,
        arguments: String,
    },
    Reasoning {
        #[serde(default)]
        id: String,
        #[serde(default)]
        summary: Vec<ReasoningSummaryPart>,
    },
    #[serde(other)]
    Other,
}

/// Detailed input token breakdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct InputTokensDetails {
    #[serde(default)]
    pub cached_tokens: u64,
}

/// Detailed output token breakdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct OutputTokensDetails {
    #[serde(default)]
    pub reasoning_tokens: u64,
}

/// Usage metrics payload attached to [`ResponsesResp`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ResponsesUsage {
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
    #[serde(default)]
    pub total_tokens: u64,
    #[serde(default)]
    pub input_tokens_details: Option<InputTokensDetails>,
    #[serde(default)]
    pub output_tokens_details: Option<OutputTokensDetails>,
}

/// Upstream error object when `status == "failed"`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResponsesErrorInfo {
    pub code: String,
    pub message: String,
}

/// Details explaining why generation stopped early.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncompleteDetails {
    pub reason: String,
}

/// Wire payload decoded from `POST /v1/responses`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResponsesResp {
    pub id: String,
    pub model: String,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub output: Vec<ResponsesOutputItem>,
    #[serde(default)]
    pub usage: ResponsesUsage,
    #[serde(default)]
    pub error: Option<ResponsesErrorInfo>,
    #[serde(default)]
    pub incomplete_details: Option<IncompleteDetails>,
}

impl ResponsesResp {
    /// Decodes a raw JSON body from `/v1/responses`.
    pub fn parse_json(raw: &str) -> Result<Self> {
        let parsed: Self = serde_json::from_str(raw)?;
        if parsed.model.trim().is_empty() {
            return Err(LlmRouterError::Protocol(
                "OpenAI response missing model identifier".to_owned(),
            ));
        }
        debug!(
            target: "llm_router",
            id = %parsed.id,
            model = %parsed.model,
            items = parsed.output.len(),
            "decoded OpenAI ResponsesResp"
        );
        Ok(parsed)
    }

    /// Concatenates all `output_text` segments across message items.
    #[must_use]
    pub fn combined_text(&self) -> String {
        let mut out = String::new();
        for item in &self.output {
            if let ResponsesOutputItem::Message { content, .. } = item {
                for part in content {
                    if let ResponsesOutputPart::OutputText { text, .. } = part {
                        out.push_str(text);
                    }
                }
            }
        }
        out
    }

    /// Returns any explicit safety refusal message contained in output parts.
    #[must_use]
    pub fn refusal_message(&self) -> Option<String> {
        for item in &self.output {
            if let ResponsesOutputItem::Message { content, .. } = item {
                for part in content {
                    if let ResponsesOutputPart::Refusal { refusal } = part {
                        return Some(refusal.clone());
                    }
                }
            }
        }
        None
    }

    /// Extracts all `function_call` output items.
    #[must_use]
    pub fn function_calls(&self) -> Vec<ResponsesFunctionCall> {
        self.output
            .iter()
            .filter_map(|item| match item {
                ResponsesOutputItem::FunctionCall {
                    id,
                    call_id,
                    name,
                    arguments,
                } => Some(ResponsesFunctionCall {
                    id: id.clone(),
                    call_id: call_id.clone(),
                    name: name.clone(),
                    arguments: arguments.clone(),
                }),
                _ => None,
            })
            .collect()
    }

    /// Returns reasoning token count reported by `output_tokens_details`.
    #[must_use]
    pub fn reasoning_tokens(&self) -> u64 {
        self.usage
            .output_tokens_details
            .map_or(0, |d| d.reasoning_tokens)
    }

    /// Normalizes this response into [`CompletionResponse`].
    pub fn to_completion_response(&self) -> Result<CompletionResponse> {
        if let Some(ref err) = self.error {
            return Err(LlmRouterError::Protocol(format!(
                "OpenAI response failed ({}): {}",
                err.code, err.message
            )));
        }
        if let Some(refusal) = self.refusal_message() {
            return Err(LlmRouterError::Protocol(format!(
                "OpenAI response refused: {refusal}"
            )));
        }

        let stop_reason = match &self.incomplete_details {
            Some(details) => details.reason.clone(),
            None => self
                .status
                .clone()
                .unwrap_or_else(|| "completed".to_owned()),
        };

        let cached_tokens = self
            .usage
            .input_tokens_details
            .map_or(0, |d| d.cached_tokens);

        Ok(CompletionResponse {
            provider: ProviderKind::OpenAi,
            model: self.model.clone(),
            text: self.combined_text(),
            stop_reason,
            usage: TokenUsage {
                prompt_tokens: self.usage.input_tokens,
                completion_tokens: self.usage.output_tokens,
                cached_tokens,
            },
            slot_id: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_message_function_calls_and_reasoning_tokens() -> Result<()> {
        let raw = r#"{
            "id": "resp_123",
            "model": "gpt-5",
            "status": "completed",
            "output": [
                {
                    "type": "reasoning",
                    "id": "rs_1",
                    "summary": [{ "type": "summary_text", "text": "Plan patch." }]
                },
                {
                    "type": "message",
                    "id": "msg_1",
                    "status": "completed",
                    "role": "assistant",
                    "content": [{ "type": "output_text", "text": "Applying edit." }]
                },
                {
                    "type": "function_call",
                    "id": "fc_1",
                    "call_id": "call_abc",
                    "name": "write_patch",
                    "arguments": "{\"file\":\"src/lib.rs\"}"
                }
            ],
            "usage": {
                "input_tokens": 500,
                "output_tokens": 120,
                "total_tokens": 620,
                "input_tokens_details": { "cached_tokens": 256 },
                "output_tokens_details": { "reasoning_tokens": 48 }
            }
        }"#;

        let resp = ResponsesResp::parse_json(raw)?;
        assert_eq!(resp.combined_text(), "Applying edit.");
        assert_eq!(resp.reasoning_tokens(), 48);
        assert_eq!(resp.function_calls().len(), 1);
        assert_eq!(resp.function_calls()[0].call_id, "call_abc");

        let normalized = resp.to_completion_response()?;
        assert_eq!(normalized.usage.cached_tokens, 256);
        assert_eq!(normalized.stop_reason, "completed");
        Ok(())
    }

    #[test]
    fn errors_when_refusal_or_upstream_error_present() -> Result<()> {
        let raw = r#"{
            "id": "resp_err",
            "model": "gpt-5",
            "status": "failed",
            "output": [],
            "error": { "code": "rate_limit", "message": "Quota exceeded" }
        }"#;
        let resp = ResponsesResp::parse_json(raw)?;
        assert!(resp.to_completion_response().is_err());
        Ok(())
    }
}
