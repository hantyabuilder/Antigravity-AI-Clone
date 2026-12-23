//! Module `codebase_intelligence::cache::cache_types`.
//!
//! Domain responsibility: content-addressed AST/embedding cache keys,
//! eviction policies, TTL/version stamps, and hit-rate telemetry for
//! incremental repository indexing.

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};

/// Eviction algorithm bounding local AST and embedding vector caches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CacheEvictionPolicy {
    #[default]
    Lru,
    Lfu,
    Fifo,
}

/// Content-addressed key combining normalized workspace path, BLAKE3/FNV hash, and grammar version.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct IndexCacheKey {
    pub file_path: String,
    pub content_digest_hex: String,
    pub schema_version: u32,
}

impl IndexCacheKey {
    /// Validates non-empty path and hexadecimal digest strings.
    pub fn validate(&self) -> Result<()> {
        if self.file_path.trim().is_empty() || self.content_digest_hex.trim().is_empty() {
            return Err(CodebaseIntelligenceError::InvalidState(
                "index cache key file_path and content_digest_hex cannot be empty".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Hit/miss counters tracking cache efficiency across incremental re-index passes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct IndexCacheStats {
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
    pub stored_bytes: usize,
}

impl IndexCacheStats {
    /// Cache hit ratio within `[0.0, 1.0]` (`0.0` when no lookups recorded).
    #[must_use]
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits.saturating_add(self.misses);
        if total == 0 {
            return 0.0;
        }
        (self.hits as f64) / (total as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_cache_keys_and_computes_hit_rate() -> Result<()> {
        let key = IndexCacheKey {
            file_path: "crates/editor_core/src/lib.rs".to_owned(),
            content_digest_hex: "a1b2c3d4".to_owned(),
            schema_version: 2,
        };
        key.validate()?;

        let stats = IndexCacheStats {
            hits: 75,
            misses: 25,
            evictions: 3,
            stored_bytes: 128_000,
        };
        assert!((stats.hit_rate() - 0.75).abs() < f64::EPSILON);
        Ok(())
    }
}
