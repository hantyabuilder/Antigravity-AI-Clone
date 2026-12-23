//! Module `llm_router::llamacpp::tokenize`.
//!
//! Domain responsibility: typed `llama.cpp` `/tokenize` and `/detokenize` JSON
//! codecs, BOS/special-token configuration, and context-window truncation
//! validation before dispatching local inference requests.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{LlmRouterError, Result};

/// Request payload transmitted to the `llama.cpp` `/tokenize` HTTP endpoint.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenizeRequest {
    pub content: String,
    #[serde(default)]
    pub add_special: bool,
    #[serde(default)]
    pub with_pieces: bool,
}

impl TokenizeRequest {
    /// Builds a validated `/tokenize` payload for raw prompt text.
    pub fn new(content: impl Into<String>, add_special: bool) -> Result<Self> {
        let text = content.into();
        if text.len() > 8 * 1024 * 1024 {
            return Err(LlmRouterError::InvalidState(format!(
                "tokenize payload ({} bytes) exceeds 8 MiB limit",
                text.len()
            )));
        }
        Ok(Self {
            content: text,
            add_special,
            with_pieces: false,
        })
    }
}

/// Optional token-piece metadata returned when `with_pieces = true`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenPiece {
    pub id: i32,
    pub piece: String,
}

/// Response payload decoded from `llama.cpp` `/tokenize`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenizeResponse {
    #[serde(default)]
    pub tokens: Vec<i32>,
    #[serde(default)]
    pub pieces: Vec<TokenPiece>,
}

impl TokenizeResponse {
    /// Returns exact token count reported by the tokenizer endpoint.
    #[must_use]
    pub fn token_count(&self) -> usize {
        if !self.tokens.is_empty() {
            self.tokens.len()
        } else {
            self.pieces.len()
        }
    }

    /// Verifies that prompt tokens plus requested generation headroom fit in `n_ctx`.
    pub fn ensure_fits_context(&self, max_predict_tokens: u32, n_ctx: u32) -> Result<usize> {
        let prompt_len = self.token_count();
        let total = prompt_len.saturating_add(max_predict_tokens as usize);
        if total > n_ctx as usize {
            return Err(LlmRouterError::BudgetExceeded {
                requested: total as u64,
                remaining: u64::from(n_ctx),
            });
        }
        debug!(
            target: "llm_router",
            prompt_tokens = prompt_len,
            max_predict_tokens,
            n_ctx,
            "verified prompt fits llama.cpp context window"
        );
        Ok(prompt_len)
    }
}

/// Request payload transmitted to `llama.cpp` `/detokenize`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetokenizeRequest {
    pub tokens: Vec<i32>,
}

/// Response payload decoded from `llama.cpp` `/detokenize`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetokenizeResponse {
    pub content: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_tokenize_request_and_checks_context_fit() -> Result<()> {
        let req = TokenizeRequest::new("fn main() {}", true)?;
        assert!(req.add_special);

        let resp: TokenizeResponse = serde_json::from_str(r#"{"tokens":[1,42,99,105]}"#)?;
        assert_eq!(resp.ensure_fits_context(512, 4096)?, 4);
        assert!(resp.ensure_fits_context(4095, 4096).is_err());
        Ok(())
    }
}
