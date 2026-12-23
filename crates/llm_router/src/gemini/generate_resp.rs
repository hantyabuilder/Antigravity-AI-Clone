//! Module `llm_router::gemini::generate_resp`.
//!
//! Domain responsibility: typed response decoder for Gemini `generateContent`,
//! separating visible response text from `thought` parts, extracting
//! function calls, and handling safety/prompt block feedback.

use crate::budget::token_budget::TokenUsage;
use crate::error::{LlmRouterError, Result};
use crate::router::router::{CompletionResponse, ProviderKind};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Extracted function invocation requested by Gemini.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeminiRespFunctionCall {
    pub name: String,
    pub args: serde_json::Value,
}

/// Individual part inside a Gemini candidate response.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeminiRespPart {
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub thought: bool,
    #[serde(default)]
    pub thought_signature: Option<String>,
    #[serde(default)]
    pub function_call: Option<GeminiRespFunctionCall>,
}

/// Candidate content wrapper.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GeminiRespContent {
    #[serde(default)]
    pub role: Option<String>,
    #[serde(default)]
    pub parts: Vec<GeminiRespPart>,
}

/// Safety evaluation entry attached to a candidate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SafetyRating {
    pub category: String,
    pub probability: String,
    #[serde(default)]
    pub blocked: bool,
}

/// Single ranked generation candidate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeminiCandidateResp {
    #[serde(default)]
    pub index: usize,
    #[serde(default)]
    pub content: Option<GeminiRespContent>,
    #[serde(default)]
    pub finish_reason: Option<String>,
    #[serde(default)]
    pub safety_ratings: Vec<SafetyRating>,
}

/// Token counters reported under `usageMetadata`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeminiUsageMetadata {
    #[serde(default)]
    pub prompt_token_count: u64,
    #[serde(default)]
    pub candidates_token_count: u64,
    #[serde(default)]
    pub thoughts_token_count: u64,
    #[serde(default)]
    pub cached_content_token_count: u64,
    #[serde(default)]
    pub total_token_count: u64,
}

impl GeminiUsageMetadata {
    /// Converts Gemini counters into normalized [`TokenUsage`].
    #[must_use]
    pub fn to_token_usage(&self) -> TokenUsage {
        TokenUsage {
            prompt_tokens: self.prompt_token_count,
            completion_tokens: self.candidates_token_count,
            cached_tokens: self.cached_content_token_count,
        }
    }
}

/// Prompt-level block feedback emitted when inputs fail safety filtering.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PromptFeedback {
    #[serde(default)]
    pub block_reason: Option<String>,
    #[serde(default)]
    pub block_reason_message: Option<String>,
}

/// Wire payload decoded from Gemini `:generateContent`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GenerateContentResp {
    #[serde(default)]
    pub candidates: Vec<GeminiCandidateResp>,
    #[serde(default)]
    pub usage_metadata: Option<GeminiUsageMetadata>,
    #[serde(default)]
    pub prompt_feedback: Option<PromptFeedback>,
    #[serde(default)]
    pub model_version: Option<String>,
}

impl GenerateContentResp {
    /// Parses a raw JSON payload returned by `:generateContent`.
    pub fn parse_json(raw: &str) -> Result<Self> {
        let parsed: Self = serde_json::from_str(raw)?;
        debug!(
            target: "llm_router",
            candidates = parsed.candidates.len(),
            model_version = ?parsed.model_version,
            "decoded Gemini GenerateContentResp"
        );
        Ok(parsed)
    }

    /// Returns visible (non-thought) text from the primary candidate.
    #[must_use]
    pub fn primary_text(&self) -> String {
        let Some(candidate) = self.candidates.first() else {
            return String::new();
        };
        let Some(content) = &candidate.content else {
            return String::new();
        };
        let mut out = String::new();
        for part in &content.parts {
            if !part.thought {
                if let Some(ref txt) = part.text {
                    out.push_str(txt);
                }
            }
        }
        out
    }

    /// Returns concatenated internal `thought` text from the primary candidate.
    #[must_use]
    pub fn thought_text(&self) -> String {
        let Some(candidate) = self.candidates.first() else {
            return String::new();
        };
        let Some(content) = &candidate.content else {
            return String::new();
        };
        let mut out = String::new();
        for part in &content.parts {
            if part.thought {
                if let Some(ref txt) = part.text {
                    if !out.is_empty() {
                        out.push('\n');
                    }
                    out.push_str(txt);
                }
            }
        }
        out
    }

    /// Extracts all `functionCall` invocations from the primary candidate.
    #[must_use]
    pub fn function_calls(&self) -> Vec<GeminiRespFunctionCall> {
        let Some(candidate) = self.candidates.first() else {
            return Vec::new();
        };
        let Some(content) = &candidate.content else {
            return Vec::new();
        };
        content
            .parts
            .iter()
            .filter_map(|p| p.function_call.clone())
            .collect()
    }

    /// Normalizes this response into [`CompletionResponse`].
    pub fn to_completion_response(&self, fallback_model: &str) -> Result<CompletionResponse> {
        if self.candidates.is_empty() {
            if let Some(ref feedback) = self.prompt_feedback {
                if let Some(ref reason) = feedback.block_reason {
                    return Err(LlmRouterError::Protocol(format!(
                        "Gemini prompt blocked: {reason}"
                    )));
                }
            }
            return Err(LlmRouterError::Protocol(
                "Gemini response contained no candidates".to_owned(),
            ));
        }

        let primary = &self.candidates[0];
        let stop_reason = primary
            .finish_reason
            .clone()
            .unwrap_or_else(|| "STOP".to_owned());

        if stop_reason == "SAFETY" {
            return Err(LlmRouterError::Protocol(
                "Gemini candidate terminated by SAFETY filter".to_owned(),
            ));
        }

        let model = self
            .model_version
            .clone()
            .unwrap_or_else(|| fallback_model.to_owned());
        let usage = self
            .usage_metadata
            .map_or_else(TokenUsage::default, |u| u.to_token_usage());

        Ok(CompletionResponse {
            provider: ProviderKind::Gemini,
            model,
            text: self.primary_text(),
            stop_reason,
            usage,
            slot_id: None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_thought_parts_from_visible_output_and_extracts_calls() -> Result<()> {
        let raw = r#"{
            "modelVersion": "gemini-2.5-pro",
            "candidates": [{
                "index": 0,
                "finishReason": "STOP",
                "content": {
                    "role": "model",
                    "parts": [
                        { "text": "Evaluating symbol dependencies.", "thought": true },
                        { "text": "Call get_symbols first." },
                        { "functionCall": { "name": "get_symbols", "args": { "crate": "editor_core" } } }
                    ]
                }
            }],
            "usageMetadata": {
                "promptTokenCount": 900,
                "candidatesTokenCount": 64,
                "thoughtsTokenCount": 32,
                "cachedContentTokenCount": 450,
                "totalTokenCount": 996
            }
        }"#;

        let resp = GenerateContentResp::parse_json(raw)?;
        assert_eq!(resp.thought_text(), "Evaluating symbol dependencies.");
        assert_eq!(resp.primary_text(), "Call get_symbols first.");
        assert_eq!(resp.function_calls().len(), 1);
        assert_eq!(resp.function_calls()[0].name, "get_symbols");

        let normalized = resp.to_completion_response("gemini-2.5-pro")?;
        assert_eq!(normalized.usage.cached_tokens, 450);
        assert_eq!(normalized.stop_reason, "STOP");
        Ok(())
    }

    #[test]
    fn rejects_prompt_feedback_blocks() -> Result<()> {
        let raw = r#"{
            "candidates": [],
            "promptFeedback": { "blockReason": "SAFETY" }
        }"#;
        let resp = GenerateContentResp::parse_json(raw)?;
        assert!(resp.to_completion_response("gemini-2.5-pro").is_err());
        Ok(())
    }
}
