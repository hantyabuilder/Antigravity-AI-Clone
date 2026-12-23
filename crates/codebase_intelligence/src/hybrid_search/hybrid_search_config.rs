//! Module `codebase_intelligence::hybrid_search::hybrid_search_config`.
//!
//! Domain responsibility: adaptive RRF fusion profiles, candidate pool
//! fan-out multipliers, and path-prefix boosting for hybrid code search.

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};
use crate::hybrid_search::hybrid_search_engine::HybridSearchConfig;
use crate::hybrid_search::hybrid_search_types::QueryIntent;

/// Full runtime settings governing two-stage lexical + semantic code search.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HybridSearchRuntimeConfig {
    pub default_weights: HybridSearchConfig,
    pub adaptive_intent_routing: bool,
    pub candidate_multiplier: usize,
    pub max_returned_hits: usize,
    pub active_file_path_boost: f64,
}

impl Default for HybridSearchRuntimeConfig {
    fn default() -> Self {
        Self {
            default_weights: HybridSearchConfig {
                rrf_k: 60.0,
                bm25_weight: 0.5,
                vector_weight: 0.5,
            },
            adaptive_intent_routing: true,
            candidate_multiplier: 3,
            max_returned_hits: 25,
            active_file_path_boost: 1.25,
        }
    }
}

impl HybridSearchRuntimeConfig {
    /// Selects either intent-calibrated RRF weights or static defaults.
    #[must_use]
    pub fn weights_for_query(&self, query: &str) -> HybridSearchConfig {
        if self.adaptive_intent_routing {
            QueryIntent::classify(query).recommended_config()
        } else {
            self.default_weights.clone()
        }
    }

    /// Validates positive RRF parameters, fan-out multipliers, and hit limits.
    pub fn validate(&self) -> Result<()> {
        if !self.default_weights.rrf_k.is_finite() || self.default_weights.rrf_k <= 0.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "hybrid search rrf_k must be finite and > 0".to_owned(),
            ));
        }
        if self.candidate_multiplier == 0 || self.max_returned_hits == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "hybrid search candidate_multiplier and max_returned_hits must be > 0".to_owned(),
            ));
        }
        if !self.active_file_path_boost.is_finite() || self.active_file_path_boost < 1.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "active_file_path_boost must be finite and >= 1.0".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_hybrid_runtime_config_and_intent_weights() -> Result<()> {
        let cfg = HybridSearchRuntimeConfig::default();
        cfg.validate()?;
        let sym = cfg.weights_for_query("EditorCoreError::InvalidState");
        assert!(sym.bm25_weight > sym.vector_weight);

        let bad = HybridSearchRuntimeConfig {
            candidate_multiplier: 0,
            ..cfg
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
