//! Module `codebase_intelligence::hybrid_search::hybrid_search_state`.
//!
//! Domain responsibility: hybrid BM25 + dense-vector retrieval execution state,
//! query-count telemetry, fallback-to-lexical flags, and fusion weight snapshots.

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::hybrid_search::hybrid_search_config::HybridSearchRuntimeConfig;
use crate::hybrid_search::hybrid_search_types::{HybridRetrievalMetrics, QueryIntent};

/// Live runtime state tracking hybrid retrieval telemetry and backend readiness.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HybridSearchState {
    pub dense_backend_ready: bool,
    pub lexical_backend_ready: bool,
    pub last_intent: Option<QueryIntent>,
    pub total_queries: u64,
    pub lexical_only_fallbacks: u64,
    pub last_metrics: HybridRetrievalMetrics,
}

impl HybridSearchState {
    /// Initializes hybrid retrieval state validated against `config`.
    pub fn from_config(config: &HybridSearchRuntimeConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            dense_backend_ready: false,
            lexical_backend_ready: false,
            last_intent: None,
            total_queries: 0,
            lexical_only_fallbacks: 0,
            last_metrics: HybridRetrievalMetrics::default(),
        })
    }

    /// Records completion of one hybrid search query.
    pub fn record_query(
        &mut self,
        intent: QueryIntent,
        used_dense: bool,
        metrics: HybridRetrievalMetrics,
    ) {
        self.total_queries = self.total_queries.saturating_add(1);
        self.last_intent = Some(intent);
        self.last_metrics = metrics;
        if !used_dense {
            self.lexical_only_fallbacks = self.lexical_only_fallbacks.saturating_add(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_queries_and_lexical_fallbacks() {
        let mut st = HybridSearchState::from_config(&HybridSearchRuntimeConfig::default()).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            state.record_query(
                QueryIntent::SymbolLookup,
                false,
                HybridRetrievalMetrics::default(),
            );
            assert_eq!(state.total_queries, 1);
            assert_eq!(state.lexical_only_fallbacks, 1);
        }
    }
}
