//! Module `llm_router::llamacpp::completion_req`.
//!
//! Domain responsibility: validated request builder for local `llama-server`
//! `/completion` payloads including sampling invariants, sticky `id_slot`
//! pinning, stop sequences, and GBNF grammar attachment.

use crate::error::{LlmRouterError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Validated sampling parameters forwarded to `llama.cpp`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LlamaCppSampling {
    pub temperature: f32,
    pub top_k: i32,
    pub top_p: f32,
    pub min_p: f32,
    pub repeat_penalty: f32,
    pub seed: Option<u64>,
}

impl Default for LlamaCppSampling {
    fn default() -> Self {
        Self {
            temperature: 0.2,
            top_k: 40,
            top_p: 0.95,
            min_p: 0.05,
            repeat_penalty: 1.05,
            seed: None,
        }
    }
}

impl LlamaCppSampling {
    /// Validates finite numerical bounds required by `llama-server`.
    pub fn validate(&self) -> Result<()> {
        if !self.temperature.is_finite() || self.temperature < 0.0 || self.temperature > 2.0 {
            return Err(LlmRouterError::InvalidState(
                "sampling temperature must be within [0.0, 2.0]".to_owned(),
            ));
        }
        if !self.top_p.is_finite() || self.top_p <= 0.0 || self.top_p > 1.0 {
            return Err(LlmRouterError::InvalidState(
                "sampling top_p must be within (0.0, 1.0]".to_owned(),
            ));
        }
        if !self.min_p.is_finite() || self.min_p < 0.0 || self.min_p > 1.0 {
            return Err(LlmRouterError::InvalidState(
                "sampling min_p must be within [0.0, 1.0]".to_owned(),
            ));
        }
        if !self.repeat_penalty.is_finite() || self.repeat_penalty <= 0.0 {
            return Err(LlmRouterError::InvalidState(
                "sampling repeat_penalty must be finite and positive".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Wire-ready `/completion` JSON request payload.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompletionReq {
    pub prompt: String,
    pub n_predict: u32,
    pub id_slot: i32,
    pub cache_prompt: bool,
    pub stream: bool,
    pub temperature: f32,
    pub top_k: i32,
    pub top_p: f32,
    pub min_p: f32,
    pub repeat_penalty: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stop: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grammar: Option<String>,
}

/// Fluent validated builder for [`CompletionReq`].
#[derive(Debug, Clone)]
pub struct CompletionReqBuilder {
    prompt: String,
    n_predict: u32,
    id_slot: i32,
    cache_prompt: bool,
    stream: bool,
    sampling: LlamaCppSampling,
    stop: Vec<String>,
    grammar: Option<String>,
}

impl CompletionReqBuilder {
    /// Initializes a builder with a formatted prompt and sane local-inference defaults.
    #[must_use]
    pub fn new(prompt: impl Into<String>) -> Self {
        Self {
            prompt: prompt.into(),
            n_predict: 1024,
            id_slot: -1,
            cache_prompt: true,
            stream: false,
            sampling: LlamaCppSampling::default(),
            stop: Vec::new(),
            grammar: None,
        }
    }

    /// Sets maximum predicted tokens (`n_predict`).
    pub fn max_tokens(&mut self, n_predict: u32) -> &mut Self {
        self.n_predict = n_predict;
        self
    }

    /// Pins the request to an explicit `llama.cpp` KV slot (`id_slot`).
    pub fn slot(&mut self, slot_id: u32) -> &mut Self {
        self.id_slot = i32::try_from(slot_id).unwrap_or(i32::MAX);
        self
    }

    /// Enables or disables KV prefix prompt caching.
    pub fn cache_prompt(&mut self, enabled: bool) -> &mut Self {
        self.cache_prompt = enabled;
        self
    }

    /// Configures SSE streaming mode.
    pub fn stream(&mut self, enabled: bool) -> &mut Self {
        self.stream = enabled;
        self
    }

    /// Replaces sampling parameters.
    pub fn sampling(&mut self, sampling: LlamaCppSampling) -> &mut Self {
        self.sampling = sampling;
        self
    }

    /// Appends a stop sequence if non-empty and not already registered.
    pub fn push_stop(&mut self, sequence: impl Into<String>) -> &mut Self {
        let seq = sequence.into();
        if !seq.is_empty() && !self.stop.contains(&seq) {
            self.stop.push(seq);
        }
        self
    }

    /// Attaches a compiled GBNF grammar string.
    pub fn grammar(&mut self, gbnf_source: impl Into<String>) -> &mut Self {
        self.grammar = Some(gbnf_source.into());
        self
    }

    /// Validates invariants and builds a wire-ready [`CompletionReq`].
    pub fn build(self) -> Result<CompletionReq> {
        if self.prompt.is_empty() {
            return Err(LlmRouterError::InvalidState(
                "llama.cpp prompt must not be empty".to_owned(),
            ));
        }
        if self.n_predict == 0 {
            return Err(LlmRouterError::InvalidState(
                "n_predict must be greater than zero".to_owned(),
            ));
        }
        self.sampling.validate()?;
        if let Some(ref g) = self.grammar {
            if g.trim().is_empty() {
                return Err(LlmRouterError::InvalidGrammar(
                    "attached GBNF grammar must not be blank".to_owned(),
                ));
            }
        }
        debug!(
            target: "llm_router",
            n_predict = self.n_predict,
            id_slot = self.id_slot,
            stream = self.stream,
            "built llama.cpp CompletionReq"
        );
        Ok(CompletionReq {
            prompt: self.prompt,
            n_predict: self.n_predict,
            id_slot: self.id_slot,
            cache_prompt: self.cache_prompt,
            stream: self.stream,
            temperature: self.sampling.temperature,
            top_k: self.sampling.top_k,
            top_p: self.sampling.top_p,
            min_p: self.sampling.min_p,
            repeat_penalty: self.sampling.repeat_penalty,
            seed: self.sampling.seed,
            stop: self.stop,
            grammar: self.grammar,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_valid_pinned_slot_request_and_omits_empty_optionals() -> Result<()> {
        let mut builder = CompletionReqBuilder::new("fn main() {");
        builder
            .max_tokens(256)
            .slot(2)
            .stream(true)
            .push_stop("<|endoftext|>")
            .grammar("root ::= [a-z]+");

        let req = builder.build()?;
        assert_eq!(req.id_slot, 2);
        assert!(req.stream);
        let json = serde_json::to_value(&req)?;
        assert_eq!(json["id_slot"], 2);
        assert!(json.get("seed").is_none());
        Ok(())
    }

    #[test]
    fn rejects_invalid_sampling_or_empty_prompt() {
        let empty = CompletionReqBuilder::new("").build();
        assert!(empty.is_err());

        let mut bad_sampling = CompletionReqBuilder::new("hello");
        bad_sampling.sampling(LlamaCppSampling {
            temperature: 4.0,
            ..LlamaCppSampling::default()
        });
        assert!(bad_sampling.build().is_err());
    }
}
