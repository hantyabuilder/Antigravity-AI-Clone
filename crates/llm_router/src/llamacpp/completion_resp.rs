//! Module `llm_router::llamacpp::completion_resp`.
//!
//! Domain responsibility: typed parser and analytics for `llama-server`
//! `/completion` JSON responses and SSE delta frames, computing KV-cache reuse
//! ratios and generation throughput.

use crate::error::{LlmRouterError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Normalized termination reason reported by `llama.cpp`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LlamaStopReason {
    Eos,
    Limit,
    StopWord,
    None,
    Other(String),
}

impl LlamaStopReason {
    /// Parses `llama-server`'s `stop_type` wire field.
    #[must_use]
    pub fn from_wire(raw: Option<&str>) -> Self {
        match raw.map(str::trim) {
            None | Some("") | Some("none") => Self::None,
            Some("eos") => Self::Eos,
            Some("limit") => Self::Limit,
            Some("word") => Self::StopWord,
            Some(other) => Self::Other(other.to_owned()),
        }
    }
}

/// Optional timing telemetry emitted by `llama.cpp`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct CompletionTimings {
    #[serde(default)]
    pub prompt_n: u32,
    #[serde(default)]
    pub prompt_ms: f64,
    #[serde(default)]
    pub predicted_n: u32,
    #[serde(default)]
    pub predicted_ms: f64,
    #[serde(default)]
    pub predicted_per_second: f64,
}

/// Full parsed `/completion` payload from local `llama-server`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompletionResp {
    #[serde(default)]
    pub content: String,
    #[serde(default)]
    pub stop: bool,
    #[serde(default)]
    pub id_slot: Option<i32>,
    #[serde(default)]
    pub tokens_evaluated: u32,
    #[serde(default)]
    pub tokens_predicted: u32,
    #[serde(default)]
    pub tokens_cached: u32,
    #[serde(default)]
    pub stop_type: Option<String>,
    #[serde(default)]
    pub truncated: bool,
    #[serde(default)]
    pub timings: Option<CompletionTimings>,
}

/// Summary metrics derived from a [`CompletionResp`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompletionSummary {
    pub stop_reason: LlamaStopReason,
    pub prompt_tokens: u32,
    pub cached_tokens: u32,
    pub generated_tokens: u32,
    pub cache_hit_ratio: f64,
    pub tokens_per_second: Option<f64>,
    pub truncated: bool,
}

impl CompletionResp {
    /// Parses a JSON response body emitted by `/completion`.
    pub fn from_json(payload: &str) -> Result<Self> {
        let resp: Self = serde_json::from_str(payload)?;
        debug!(
            target: "llm_router",
            evaluated = resp.tokens_evaluated,
            predicted = resp.tokens_predicted,
            cached = resp.tokens_cached,
            "parsed llama.cpp CompletionResp"
        );
        Ok(resp)
    }

    /// Parses a single SSE `data: ...` line, returning `Ok(None)` on heartbeat or `[DONE]`.
    pub fn parse_sse_line(line: &str) -> Result<Option<Self>> {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with(':') {
            return Ok(None);
        }
        let Some(data) = trimmed.strip_prefix("data:") else {
            return Err(LlmRouterError::Protocol(format!(
                "unexpected llama.cpp SSE line prefix: '{trimmed}'"
            )));
        };
        let body = data.trim();
        if body.is_empty() || body == "[DONE]" {
            return Ok(None);
        }
        Ok(Some(Self::from_json(body)?))
    }

    /// Computes normalized stop reason, KV cache hit rate, and generation speed.
    #[must_use]
    pub fn summarize(&self) -> CompletionSummary {
        let total_prompt = self.tokens_evaluated.saturating_add(self.tokens_cached);
        let cache_hit_ratio = if total_prompt > 0 {
            f64::from(self.tokens_cached) / f64::from(total_prompt)
        } else {
            0.0
        };
        let tokens_per_second = self.timings.as_ref().and_then(|t| {
            if t.predicted_per_second.is_finite() && t.predicted_per_second > 0.0 {
                Some(t.predicted_per_second)
            } else if t.predicted_ms > 0.0 && t.predicted_n > 0 {
                Some((f64::from(t.predicted_n) * 1000.0) / t.predicted_ms)
            } else {
                None
            }
        });
        CompletionSummary {
            stop_reason: LlamaStopReason::from_wire(self.stop_type.as_deref()),
            prompt_tokens: self.tokens_evaluated,
            cached_tokens: self.tokens_cached,
            generated_tokens: self.tokens_predicted,
            cache_hit_ratio,
            tokens_per_second,
            truncated: self.truncated,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_completion_response_and_calculates_cache_hit_ratio() -> Result<()> {
        let raw = r#"{
            "content": "pub fn ok() {}",
            "stop": true,
            "id_slot": 1,
            "tokens_evaluated": 100,
            "tokens_cached": 300,
            "tokens_predicted": 40,
            "stop_type": "eos",
            "truncated": false,
            "timings": { "predicted_n": 40, "predicted_ms": 500.0, "predicted_per_second": 80.0 }
        }"#;
        let resp = CompletionResp::from_json(raw)?;
        let summary = resp.summarize();
        assert_eq!(summary.stop_reason, LlamaStopReason::Eos);
        assert_eq!(summary.cache_hit_ratio, 0.75);
        assert_eq!(summary.tokens_per_second, Some(80.0));
        Ok(())
    }

    #[test]
    fn parses_sse_lines_and_ignores_done_marker() -> Result<()> {
        assert!(CompletionResp::parse_sse_line("data: [DONE]")?.is_none());
        let chunk = CompletionResp::parse_sse_line(r#"data: {"content":"hi","stop":false}"#)?;
        assert_eq!(chunk.map(|c| c.content), Some("hi".to_owned()));
        assert!(CompletionResp::parse_sse_line("invalid line").is_err());
        Ok(())
    }
}
