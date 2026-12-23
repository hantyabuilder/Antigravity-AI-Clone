//! Module `codebase_intelligence::hybrid_search::hybrid_search_types`.
//!
//! Domain responsibility: automatic query intent classification, dynamic
//! BM25/vector RRF weighting profiles, scope filters, snippet match highlights,
//! and multi-stage retrieval latency telemetry.

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};

use super::hybrid_search_engine::{FusedHit, HybridSearchConfig};

/// Detected user or agent search intent used to tune lexical vs semantic weights.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueryIntent {
    ExactSymbolLookup,
    #[default]
    SemanticConcept,
    ErrorMessageTrace,
    FilePathSearch,
}

impl QueryIntent {
    /// Classifies raw query text into an intent for adaptive hybrid weighting.
    #[must_use]
    pub fn classify(query: &str) -> Self {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Self::SemanticConcept;
        }
        if (trimmed.contains('/') || trimmed.ends_with(".rs") || trimmed.ends_with(".ts"))
            && !trimmed.contains(' ')
        {
            return Self::FilePathSearch;
        }
        if trimmed.contains("::")
            || trimmed.contains('_')
            || trimmed.starts_with("fn ")
            || trimmed.starts_with("struct ")
        {
            return Self::ExactSymbolLookup;
        }
        let lower = trimmed.to_ascii_lowercase();
        if lower.contains("error") || lower.contains("panic") || lower.contains("cannot ") {
            return Self::ErrorMessageTrace;
        }
        Self::SemanticConcept
    }

    /// Returns calibrated RRF weights tailored to this query intent.
    #[must_use]
    pub const fn recommended_config(self) -> HybridSearchConfig {
        match self {
            Self::ExactSymbolLookup | Self::FilePathSearch => HybridSearchConfig {
                rrf_k: 45.0,
                bm25_weight: 0.78,
                vector_weight: 0.22,
            },
            Self::ErrorMessageTrace => HybridSearchConfig {
                rrf_k: 60.0,
                bm25_weight: 0.60,
                vector_weight: 0.40,
            },
            Self::SemanticConcept => HybridSearchConfig {
                rrf_k: 60.0,
                bm25_weight: 0.35,
                vector_weight: 0.65,
            },
        }
    }
}

/// Filtering and cutoff parameters constraining hybrid retrieval results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchScopeFilter {
    pub include_paths: Vec<String>,
    pub exclude_paths: Vec<String>,
    pub languages: Vec<String>,
    pub max_results: usize,
    pub min_rrf_score: f64,
}

impl Default for SearchScopeFilter {
    fn default() -> Self {
        Self {
            include_paths: Vec::new(),
            exclude_paths: vec!["target/".to_owned(), "node_modules/".to_owned()],
            languages: Vec::new(),
            max_results: 25,
            min_rrf_score: 0.0,
        }
    }
}

impl SearchScopeFilter {
    /// Validates finite minimum score threshold and non-zero result limit.
    pub fn validate(&self) -> Result<()> {
        if self.max_results == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "hybrid search max_results must be greater than zero".to_owned(),
            ));
        }
        if !self.min_rrf_score.is_finite() || self.min_rrf_score < 0.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "min_rrf_score must be finite and non-negative".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Byte span highlighting a matched token inside a ranked snippet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HighlightSpan {
    pub byte_start: usize,
    pub byte_end: usize,
}

/// Enriched hybrid search hit ready for UI display or agent context assembly.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RankedSearchResult {
    pub fused: FusedHit,
    pub file_path: String,
    pub language: Option<String>,
    pub highlights: Vec<HighlightSpan>,
}

/// Stage-by-stage timing and candidate funnel telemetry for retrieval tuning.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct HybridRetrievalMetrics {
    pub bm25_candidates: usize,
    pub vector_candidates: usize,
    pub deduped_total: usize,
    pub returned_count: usize,
    pub bm25_latency_ms: u64,
    pub vector_latency_ms: u64,
    pub fusion_latency_ms: u64,
}

impl HybridRetrievalMetrics {
    /// End-to-end wall time assuming parallel BM25 + vector dispatch followed by fusion.
    #[must_use]
    pub fn total_parallel_latency_ms(&self) -> u64 {
        self.bm25_latency_ms
            .max(self.vector_latency_ms)
            .saturating_add(self.fusion_latency_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_query_intent_and_selects_rrf_weights() {
        assert_eq!(
            QueryIntent::classify("crates/editor_core/src/rope/buffer.rs"),
            QueryIntent::FilePathSearch
        );
        assert_eq!(
            QueryIntent::classify("llm_router::RouterEngine"),
            QueryIntent::ExactSymbolLookup
        );
        assert_eq!(
            QueryIntent::classify("cannot borrow as mutable more than once"),
            QueryIntent::ErrorMessageTrace
        );
        assert_eq!(
            QueryIntent::classify("how does incremental syntax highlighting work"),
            QueryIntent::SemanticConcept
        );

        let sym_cfg = QueryIntent::ExactSymbolLookup.recommended_config();
        assert!(sym_cfg.bm25_weight > sym_cfg.vector_weight);
        let sem_cfg = QueryIntent::SemanticConcept.recommended_config();
        assert!(sem_cfg.vector_weight > sem_cfg.bm25_weight);
    }

    #[test]
    fn validates_scope_filter_and_parallel_latency() -> Result<()> {
        SearchScopeFilter::default().validate()?;
        let bad = SearchScopeFilter {
            max_results: 0,
            ..SearchScopeFilter::default()
        };
        assert!(bad.validate().is_err());

        let metrics = HybridRetrievalMetrics {
            bm25_candidates: 40,
            vector_candidates: 40,
            deduped_total: 62,
            returned_count: 15,
            bm25_latency_ms: 8,
            vector_latency_ms: 14,
            fusion_latency_ms: 2,
        };
        assert_eq!(metrics.total_parallel_latency_ms(), 16);
        Ok(())
    }
}
