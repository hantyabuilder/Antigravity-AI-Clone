//! Reciprocal Rank Fusion (RRF) combining BM25 lexical and vector similarity rankings.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};

/// Ranked hit emitted by either a BM25 (`tantivy`) or vector index query.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SearchHit {
    pub doc_id: String,
    pub raw_score: f64,
    pub snippet: String,
}

/// Fused hybrid search entry ordered by weighted Reciprocal Rank Fusion score.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FusedHit {
    pub doc_id: String,
    pub rrf_score: f64,
    pub bm25_rank: Option<usize>,
    pub vector_rank: Option<usize>,
    pub snippet: String,
}

/// Fusion weights and smoothing constant `k` for [`HybridSearchEngine`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HybridSearchConfig {
    /// RRF smoothing constant (commonly `60.0`).
    pub rrf_k: f64,
    /// Relative weight assigned to lexical BM25 rankings.
    pub bm25_weight: f64,
    /// Relative weight assigned to dense vector rankings.
    pub vector_weight: f64,
}

impl Default for HybridSearchConfig {
    fn default() -> Self {
        Self {
            rrf_k: 60.0,
            bm25_weight: 0.5,
            vector_weight: 0.5,
        }
    }
}

/// Fuses lexical and semantic retrieval lists into a single deduplicated ranking.
#[derive(Debug, Clone)]
pub struct HybridSearchEngine {
    config: HybridSearchConfig,
}

impl HybridSearchEngine {
    /// Validates weights and creates a new hybrid rank fusion engine.
    pub fn new(config: HybridSearchConfig) -> Result<Self> {
        if config.rrf_k <= 0.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "rrf_k must be strictly positive".to_owned(),
            ));
        }
        if config.bm25_weight < 0.0 || config.vector_weight < 0.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "fusion weights cannot be negative".to_owned(),
            ));
        }
        Ok(Self { config })
    }

    /// Merges BM25 and vector hits using weighted Reciprocal Rank Fusion.
    #[must_use]
    pub fn fuse(
        &self,
        bm25_hits: &[SearchHit],
        vector_hits: &[SearchHit],
        top_k: usize,
    ) -> Vec<FusedHit> {
        let mut by_doc: HashMap<String, FusedHit> = HashMap::new();

        for (idx, hit) in bm25_hits.iter().enumerate() {
            let rank = idx + 1;
            let contrib = self.config.bm25_weight / (self.config.rrf_k + rank as f64);
            let entry = by_doc.entry(hit.doc_id.clone()).or_insert_with(|| FusedHit {
                doc_id: hit.doc_id.clone(),
                rrf_score: 0.0,
                bm25_rank: None,
                vector_rank: None,
                snippet: hit.snippet.clone(),
            });
            if entry.bm25_rank.is_none() {
                entry.bm25_rank = Some(rank);
                entry.rrf_score += contrib;
            }
        }

        for (idx, hit) in vector_hits.iter().enumerate() {
            let rank = idx + 1;
            let contrib = self.config.vector_weight / (self.config.rrf_k + rank as f64);
            let entry = by_doc.entry(hit.doc_id.clone()).or_insert_with(|| FusedHit {
                doc_id: hit.doc_id.clone(),
                rrf_score: 0.0,
                bm25_rank: None,
                vector_rank: None,
                snippet: hit.snippet.clone(),
            });
            if entry.vector_rank.is_none() {
                entry.vector_rank = Some(rank);
                entry.rrf_score += contrib;
            }
            if entry.snippet.is_empty() && !hit.snippet.is_empty() {
                entry.snippet.clone_from(&hit.snippet);
            }
        }

        let mut merged: Vec<FusedHit> = by_doc.into_values().collect();
        merged.sort_by(|a, b| {
            b.rrf_score
                .total_cmp(&a.rrf_score)
                .then_with(|| a.doc_id.cmp(&b.doc_id))
        });
        merged.truncate(top_k);
        merged
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn document_present_in_both_lists_outranks_single_list_hits() -> Result<()> {
        let engine = HybridSearchEngine::new(HybridSearchConfig::default())?;
        let bm25 = vec![
            SearchHit { doc_id: "only_bm25".to_owned(), raw_score: 9.0, snippet: "a".to_owned() },
            SearchHit { doc_id: "both".to_owned(), raw_score: 7.5, snippet: "b".to_owned() },
        ];
        let vector = vec![
            SearchHit { doc_id: "both".to_owned(), raw_score: 0.91, snippet: "b".to_owned() },
            SearchHit { doc_id: "only_vec".to_owned(), raw_score: 0.88, snippet: "c".to_owned() },
        ];
        let fused = engine.fuse(&bm25, &vector, 5);
        assert_eq!(fused[0].doc_id, "both");
        assert_eq!(fused[0].bm25_rank, Some(2));
        assert_eq!(fused[0].vector_rank, Some(1));
        Ok(())
    }
}
