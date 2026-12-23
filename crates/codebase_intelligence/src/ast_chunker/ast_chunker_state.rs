//! Module `codebase_intelligence::ast_chunker::ast_chunker_state`.
//!
//! Domain responsibility: cumulative AST chunking statistics across workspace
//! files, oversized-node splits, and unsupported-file fallback tallies.

use serde::{Deserialize, Serialize};

use crate::ast_chunker::ast_chunker_config::AstChunkerConfig;
use crate::error::Result;

/// Aggregate runtime counters maintained by [`crate::ast_chunker::ast_chunker_engine::AstChunkerEngine`].
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AstChunkerState {
    pub files_processed: u64,
    pub chunks_emitted: u64,
    pub oversized_splits: u64,
    pub fallback_text_files: u64,
    pub max_chunk_bytes: usize,
}

impl AstChunkerState {
    /// Initializes chunker counters validated against `config`.
    pub fn from_config(config: &AstChunkerConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            files_processed: 0,
            chunks_emitted: 0,
            oversized_splits: 0,
            fallback_text_files: 0,
            max_chunk_bytes: config.max_chunk_bytes,
        })
    }

    /// Records the outcome of chunking one source file.
    pub fn record_file(&mut self, emitted_chunks: usize, oversized_splits: usize, used_fallback: bool) {
        self.files_processed = self.files_processed.saturating_add(1);
        self.chunks_emitted = self.chunks_emitted.saturating_add(emitted_chunks as u64);
        self.oversized_splits = self.oversized_splits.saturating_add(oversized_splits as u64);
        if used_fallback {
            self.fallback_text_files = self.fallback_text_files.saturating_add(1);
        }
    }

    /// Average chunks produced per processed file.
    #[must_use]
    pub fn average_chunks_per_file(&self) -> f64 {
        if self.files_processed == 0 {
            0.0
        } else {
            (self.chunks_emitted as f64) / (self.files_processed as f64)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_chunk_counts_and_averages() {
        let mut st = AstChunkerState::from_config(&AstChunkerConfig::default()).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            state.record_file(6, 1, false);
            state.record_file(2, 0, true);
            assert_eq!(state.files_processed, 2);
            assert_eq!(state.fallback_text_files, 1);
            assert!((state.average_chunks_per_file() - 4.0).abs() < 0.001);
        }
    }
}
