//! Module `codebase_intelligence::bm25::bm25_config`.
//!
//! Domain responsibility: Okapi BM25 `k1`/`b` saturation hyperparameters,
//! identifier tokenization profile, and query term limits for lexical search.

use serde::{Deserialize, Serialize};

use crate::bm25::bm25_types::Bm25TokenizerProfile;
use crate::error::{CodebaseIntelligenceError, Result};

/// Configuration governing Okapi BM25 scoring and code identifier tokenization.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Bm25Config {
    pub k1: f64,
    pub b: f64,
    pub tokenizer: Bm25TokenizerProfile,
    pub min_token_len: usize,
    pub max_query_terms: usize,
}

impl Default for Bm25Config {
    fn default() -> Self {
        Self {
            k1: 1.5,
            b: 0.75,
            tokenizer: Bm25TokenizerProfile::CodeIdentifiers,
            min_token_len: 2,
            max_query_terms: 64,
        }
    }
}

impl Bm25Config {
    /// Validates finite BM25 constants (`k1 >= 0`, `0 <= b <= 1`) and positive limits.
    pub fn validate(&self) -> Result<()> {
        if !self.k1.is_finite() || self.k1 < 0.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "BM25 k1 must be finite and >= 0".to_owned(),
            ));
        }
        if !self.b.is_finite() || self.b < 0.0 || self.b > 1.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "BM25 b must be finite within [0.0, 1.0]".to_owned(),
            ));
        }
        if self.min_token_len == 0 || self.max_query_terms == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "BM25 min_token_len and max_query_terms must be > 0".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_bm25_k1_and_b_bounds() -> Result<()> {
        Bm25Config::default().validate()?;
        let bad_b = Bm25Config {
            b: 1.5,
            ..Bm25Config::default()
        };
        assert!(bad_b.validate().is_err());
        Ok(())
    }
}
