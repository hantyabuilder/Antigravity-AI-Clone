//! Module `codebase_intelligence::vector_index::vector_index_types`.
//!
//! Domain responsibility: similarity distance metrics, HNSW/quantization index
//! parameters, chunk metadata filters, and ranked vector search hit schemas.

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};

/// Distance metric used when scoring dense embedding vectors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DistanceMetric {
    #[default]
    Cosine,
    DotProduct,
    EuclideanL2,
}

/// Scalar quantization bit-width trading index RAM for recall speed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VectorQuantization {
    #[default]
    Float32,
    Float16,
    Int8Scalar,
}

/// Configuration controlling local semantic vector index sizing and HNSW recall.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct VectorIndexConfig {
    pub dimensions: usize,
    pub metric: DistanceMetric,
    pub quantization: VectorQuantization,
    pub hnsw_m: usize,
    pub ef_construction: usize,
    pub ef_search: usize,
}

impl Default for VectorIndexConfig {
    fn default() -> Self {
        Self {
            dimensions: 1_024,
            metric: DistanceMetric::Cosine,
            quantization: VectorQuantization::Float32,
            hnsw_m: 16,
            ef_construction: 128,
            ef_search: 64,
        }
    }
}

impl VectorIndexConfig {
    /// Validates non-zero embedding dimensionality and HNSW graph parameters.
    pub fn validate(&self) -> Result<()> {
        if self.dimensions == 0 || self.hnsw_m == 0 || self.ef_construction == 0 || self.ef_search == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "vector index dimensions and HNSW parameters must be > 0".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Stored metadata attached to an indexed code or symbol chunk vector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexedChunkMetadata {
    pub chunk_id: String,
    pub file_path: String,
    pub language: String,
    pub symbol_name: Option<String>,
    pub start_line: usize,
    pub end_line: usize,
    pub content_hash: u64,
}

/// Single similarity hit returned from vector retrieval.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VectorSearchHit {
    pub chunk: IndexedChunkMetadata,
    pub score: f32,
    pub rank: usize,
}

/// Filter predicates narrowing candidate chunks during vector query execution.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct VectorSearchQuery {
    pub top_k: usize,
    pub min_score: f32,
    pub language_filter: Vec<String>,
    pub path_prefix: Option<String>,
}

impl VectorSearchQuery {
    /// Evaluates whether `meta` satisfies optional language and path constraints.
    #[must_use]
    pub fn matches_metadata(&self, meta: &IndexedChunkMetadata) -> bool {
        if let Some(prefix) = &self.path_prefix {
            if !meta.file_path.starts_with(prefix.as_str()) {
                return false;
            }
        }
        if !self.language_filter.is_empty()
            && !self
                .language_filter
                .iter()
                .any(|lang| lang.eq_ignore_ascii_case(&meta.language))
        {
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_config_and_metadata_filters() -> Result<()> {
        VectorIndexConfig::default().validate()?;
        let zero_dim = VectorIndexConfig {
            dimensions: 0,
            ..VectorIndexConfig::default()
        };
        assert!(zero_dim.validate().is_err());

        let meta = IndexedChunkMetadata {
            chunk_id: "c-1".to_owned(),
            file_path: "crates/editor_core/src/rope/buffer.rs".to_owned(),
            language: "Rust".to_owned(),
            symbol_name: Some("RopeBuffer".to_owned()),
            start_line: 1,
            end_line: 40,
            content_hash: 99,
        };
        let query = VectorSearchQuery {
            top_k: 5,
            min_score: 0.7,
            language_filter: vec!["rust".to_owned()],
            path_prefix: Some("crates/editor_core/".to_owned()),
        };
        assert!(query.matches_metadata(&meta));
        Ok(())
    }
}
