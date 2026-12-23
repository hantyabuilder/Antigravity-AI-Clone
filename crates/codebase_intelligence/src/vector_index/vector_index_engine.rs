//! Parallel cosine-similarity vector index backing hybrid BM25 + dense code retrieval.

use std::collections::HashMap;

use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{CodebaseIntelligenceError, Result};

/// Indexed dense code embedding normalized to unit L2 length on insertion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VectorEntry {
    pub id: String,
    pub file_path: String,
    pub symbol_hint: Option<String>,
    pub embedding: Vec<f32>,
}

/// Ranked nearest-neighbor hit returned by [`VectorIndexEngine::search`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VectorHit {
    pub id: String,
    pub file_path: String,
    pub symbol_hint: Option<String>,
    pub score: f32,
}

/// Dimension-checked dense vector store using `rayon` for fast exact top-K cosine search.
#[derive(Debug, Clone)]
pub struct VectorIndexEngine {
    dims: usize,
    entries: HashMap<String, VectorEntry>,
}

impl VectorIndexEngine {
    /// Creates a new vector index expecting embeddings of length `dims`.
    pub fn new(dims: usize) -> Result<Self> {
        if dims == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "vector index dimensions must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            dims,
            entries: HashMap::new(),
        })
    }

    /// Inserts or replaces an embedding after validating dimensionality and normalizing L2 norm.
    pub fn upsert(&mut self, mut entry: VectorEntry) -> Result<()> {
        if entry.embedding.len() != self.dims {
            return Err(CodebaseIntelligenceError::InvalidState(format!(
                "expected {}-dim embedding, got {}",
                self.dims,
                entry.embedding.len()
            )));
        }
        normalize_in_place(&mut entry.embedding)?;
        self.entries.insert(entry.id.clone(), entry);
        Ok(())
    }

    /// Removes all indexed chunks originating from `file_path`.
    pub fn remove_by_file(&mut self, file_path: &str) -> usize {
        let before = self.entries.len();
        self.entries.retain(|_, e| e.file_path != file_path);
        before.saturating_sub(self.entries.len())
    }

    /// Performs parallel cosine similarity search returning at most `top_k` descending hits.
    pub fn search(&self, query: &[f32], top_k: usize) -> Result<Vec<VectorHit>> {
        if query.len() != self.dims {
            return Err(CodebaseIntelligenceError::InvalidState(format!(
                "expected {}-dim query vector, got {}",
                self.dims,
                query.len()
            )));
        }
        if top_k == 0 || self.entries.is_empty() {
            return Ok(Vec::new());
        }

        let mut normalized_query = query.to_vec();
        normalize_in_place(&mut normalized_query)?;

        let mut scored: Vec<VectorHit> = self
            .entries
            .par_iter()
            .map(|(_, entry)| {
                let score = entry
                    .embedding
                    .iter()
                    .zip(normalized_query.iter())
                    .map(|(a, b)| a * b)
                    .sum();
                VectorHit {
                    id: entry.id.clone(),
                    file_path: entry.file_path.clone(),
                    symbol_hint: entry.symbol_hint.clone(),
                    score,
                }
            })
            .collect();

        scored.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| a.id.cmp(&b.id))
        });
        scored.truncate(top_k);
        debug!(
            target: "codebase_intelligence",
            indexed = self.entries.len(),
            returned = scored.len(),
            "completed parallel vector search"
        );
        Ok(scored)
    }

    /// Total vectors stored in the index.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` when the index contains no vectors.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

fn normalize_in_place(vec: &mut [f32]) -> Result<()> {
    let mut sum_sq = 0.0f32;
    for &v in vec.iter() {
        if !v.is_finite() {
            return Err(CodebaseIntelligenceError::InvalidState(
                "embedding contains NaN or infinite component".to_owned(),
            ));
        }
        sum_sq += v * v;
    }
    let norm = sum_sq.sqrt();
    if norm <= f32::EPSILON {
        return Err(CodebaseIntelligenceError::InvalidState(
            "cannot index a zero-norm embedding vector".to_owned(),
        ));
    }
    for v in vec.iter_mut() {
        *v /= norm;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_nearest_vectors_and_evicts_by_file() -> Result<()> {
        let mut index = VectorIndexEngine::new(3)?;
        index.upsert(VectorEntry {
            id: "c1".to_owned(),
            file_path: "src/rope.rs".to_owned(),
            symbol_hint: Some("RopeBuffer".to_owned()),
            embedding: vec![1.0, 0.0, 0.0],
        })?;
        index.upsert(VectorEntry {
            id: "c2".to_owned(),
            file_path: "src/router.rs".to_owned(),
            symbol_hint: Some("LlmRouter".to_owned()),
            embedding: vec![0.0, 1.0, 0.0],
        })?;

        let hits = index.search(&[0.9, 0.1, 0.0], 2)?;
        assert_eq!(hits[0].id, "c1");
        assert!(hits[0].score > hits[1].score);

        assert_eq!(index.remove_by_file("src/rope.rs"), 1);
        assert_eq!(index.len(), 1);
        Ok(())
    }
}
