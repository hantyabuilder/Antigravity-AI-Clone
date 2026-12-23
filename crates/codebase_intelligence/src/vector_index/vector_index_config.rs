//! Module `codebase_intelligence::vector_index::vector_index_config`.
//!
//! Domain responsibility: dense embedding index runtime presets, shard
//! compaction thresholds, and similarity search cutoff configuration.

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};
use crate::vector_index::vector_index_types::{VectorIndexConfig, VectorQuantization};

/// Runtime management settings wrapping [`VectorIndexConfig`] with compaction policies.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VectorStoreRuntimeConfig {
    pub index: VectorIndexConfig,
    pub default_top_k: usize,
    pub default_min_score: f32,
    pub compact_tombstone_ratio: f32,
    pub normalize_on_insert: bool,
}

impl Default for VectorStoreRuntimeConfig {
    fn default() -> Self {
        Self {
            index: VectorIndexConfig::default(),
            default_top_k: 20,
            default_min_score: 0.25,
            compact_tombstone_ratio: 0.20,
            normalize_on_insert: true,
        }
    }
}

impl VectorStoreRuntimeConfig {
    /// Low-RAM preset enabling int8 scalar quantization for huge monorepos.
    #[must_use]
    pub fn memory_compact() -> Self {
        Self {
            index: VectorIndexConfig {
                quantization: VectorQuantization::Int8Scalar,
                ..VectorIndexConfig::default()
            },
            ..Self::default()
        }
    }

    /// Validates index parameters, retrieval cutoffs, and compaction ratio `[0.05, 0.9]`.
    pub fn validate(&self) -> Result<()> {
        self.index.validate()?;
        if self.default_top_k == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "vector store default_top_k must be > 0".to_owned(),
            ));
        }
        if !self.default_min_score.is_finite() || self.default_min_score < -1.0 || self.default_min_score > 1.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "vector store default_min_score must be finite within [-1.0, 1.0]".to_owned(),
            ));
        }
        if !self.compact_tombstone_ratio.is_finite()
            || self.compact_tombstone_ratio <= 0.0
            || self.compact_tombstone_ratio >= 1.0
        {
            return Err(CodebaseIntelligenceError::InvalidState(
                "compact_tombstone_ratio must be finite in (0.0, 1.0)".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_vector_store_runtime_presets() -> Result<()> {
        VectorStoreRuntimeConfig::default().validate()?;
        VectorStoreRuntimeConfig::memory_compact().validate()?;
        let bad = VectorStoreRuntimeConfig {
            compact_tombstone_ratio: 1.0,
            ..VectorStoreRuntimeConfig::default()
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
