//! Content-addressed LRU cache storing serialized AST, RepoMap, and embedding index entries.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{CodebaseIntelligenceError, Result};

/// Serializable cache entry paired with recency metadata for deterministic LRU eviction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct CacheEntry {
    key: String,
    content_hash: u64,
    payload: Vec<u8>,
    last_access_tick: u64,
}

/// Hit/miss and retention telemetry emitted by [`CacheEngine::stats`].
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CacheStats {
    pub entry_count: usize,
    pub total_bytes: usize,
    pub hits: u64,
    pub misses: u64,
    pub evictions: u64,
    pub hit_rate: f64,
}

/// Byte-budgeted content-addressed cache keyed by `(logical_key, content_hash)`.
#[derive(Debug, Clone)]
pub struct CacheEngine {
    max_bytes: usize,
    entries: BTreeMap<String, CacheEntry>,
    total_bytes: usize,
    tick: u64,
    hits: u64,
    misses: u64,
    evictions: u64,
}

impl CacheEngine {
    /// Constructs a new cache enforcing `max_bytes` across retained payload bytes.
    pub fn new(max_bytes: usize) -> Result<Self> {
        if max_bytes == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "index cache max_bytes must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            max_bytes,
            entries: BTreeMap::new(),
            total_bytes: 0,
            tick: 0,
            hits: 0,
            misses: 0,
            evictions: 0,
        })
    }

    /// Computes a deterministic 64-bit FNV-1a content digest for cache keying.
    #[must_use]
    pub fn hash_bytes(bytes: &[u8]) -> u64 {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for &b in bytes {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }
        hash
    }

    /// Stores a payload indexed by `key` and its content digest, evicting LRU entries if needed.
    pub fn put(&mut self, key: impl Into<String>, content_hash: u64, payload: Vec<u8>) -> Result<()> {
        let key_str = key.into();
        if key_str.trim().is_empty() {
            return Err(CodebaseIntelligenceError::InvalidState(
                "cache key cannot be empty".to_owned(),
            ));
        }
        if payload.len() > self.max_bytes {
            return Err(CodebaseIntelligenceError::InvalidState(format!(
                "cache payload ({} bytes) exceeds max_bytes ({})",
                payload.len(),
                self.max_bytes
            )));
        }

        if let Some(prev) = self.entries.remove(&key_str) {
            self.total_bytes = self.total_bytes.saturating_sub(prev.payload.len());
        }
        self.tick = self.tick.saturating_add(1);
        let len = payload.len();
        self.entries.insert(
            key_str.clone(),
            CacheEntry {
                key: key_str,
                content_hash,
                payload,
                last_access_tick: self.tick,
            },
        );
        self.total_bytes = self.total_bytes.saturating_add(len);
        self.evict_lru();
        Ok(())
    }

    /// Retrieves a cached payload only when both `key` and `content_hash` match.
    pub fn get(&mut self, key: &str, expected_hash: u64) -> Option<&[u8]> {
        self.tick = self.tick.saturating_add(1);
        let tick = self.tick;
        let matches = self
            .entries
            .get(key)
            .is_some_and(|e| e.content_hash == expected_hash);
        if !matches {
            self.misses = self.misses.saturating_add(1);
            return None;
        }
        if let Some(entry) = self.entries.get_mut(key) {
            entry.last_access_tick = tick;
            self.hits = self.hits.saturating_add(1);
            return Some(&entry.payload);
        }
        self.misses = self.misses.saturating_add(1);
        None
    }

    /// Removes a single entry by key.
    pub fn invalidate(&mut self, key: &str) -> bool {
        if let Some(removed) = self.entries.remove(key) {
            self.total_bytes = self.total_bytes.saturating_sub(removed.payload.len());
            true
        } else {
            false
        }
    }

    /// Returns aggregate hit/miss and memory telemetry.
    #[must_use]
    pub fn stats(&self) -> CacheStats {
        let total = self.hits.saturating_add(self.misses);
        let hit_rate = if total == 0 {
            0.0
        } else {
            (self.hits as f64) / (total as f64)
        };
        CacheStats {
            entry_count: self.entries.len(),
            total_bytes: self.total_bytes,
            hits: self.hits,
            misses: self.misses,
            evictions: self.evictions,
            hit_rate,
        }
    }

    /// Serializes retained cache entries to JSON for workspace warm-restarts.
    pub fn export_json(&self) -> Result<String> {
        let items: Vec<&CacheEntry> = self.entries.values().collect();
        Ok(serde_json::to_string(&items)?)
    }

    /// Restores entries from JSON emitted by [`Self::export_json`].
    pub fn import_json(&mut self, json: &str) -> Result<usize> {
        let items: Vec<CacheEntry> = serde_json::from_str(json)?;
        let mut loaded = 0usize;
        for item in items {
            if item.payload.len() <= self.max_bytes {
                self.put(item.key, item.content_hash, item.payload)?;
                loaded = loaded.saturating_add(1);
            }
        }
        debug!(target: "codebase_intelligence", loaded, "restored index cache entries");
        Ok(loaded)
    }

    fn evict_lru(&mut self) {
        while self.total_bytes > self.max_bytes {
            let victim_key = self
                .entries
                .values()
                .min_by_key(|e| e.last_access_tick)
                .map(|e| e.key.clone());
            let Some(key) = victim_key else {
                break;
            };
            if let Some(removed) = self.entries.remove(&key) {
                self.total_bytes = self.total_bytes.saturating_sub(removed.payload.len());
                self.evictions = self.evictions.saturating_add(1);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_lru_rejects_stale_hash_and_roundtrips_json() -> Result<()> {
        let mut cache = CacheEngine::new(10)?;
        let h1 = CacheEngine::hash_bytes(b"v1");
        let h2 = CacheEngine::hash_bytes(b"v2");
        let h3 = CacheEngine::hash_bytes(b"v3");

        cache.put("a.rs", h1, vec![1, 2, 3, 4])?;
        cache.put("b.rs", h2, vec![5, 6, 7, 8])?;
        assert_eq!(cache.get("a.rs", h1), Some(&[1, 2, 3, 4][..]));
        assert_eq!(cache.get("a.rs", h2), None); // stale hash miss

        // Adding c.rs must evict b.rs (least recently accessed).
        cache.put("c.rs", h3, vec![9, 10, 11, 12])?;
        assert!(cache.get("b.rs", h2).is_none());
        assert!(cache.get("a.rs", h1).is_some());
        assert_eq!(cache.stats().evictions, 1);

        let exported = cache.export_json()?;
        let mut restored = CacheEngine::new(10)?;
        assert_eq!(restored.import_json(&exported)?, 2);
        Ok(())
    }
}
