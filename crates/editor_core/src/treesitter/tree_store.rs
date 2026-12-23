//! Module `editor_core::treesitter::tree_store`.
//!
//! Domain responsibility: bounded per-buffer syntax-tree snapshot repository
//! supporting version-monotonic updates, syntax error tracking, and LRU eviction.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tracing::debug;

/// Memory and capacity limits governing [`TreeStore`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeStoreConfig {
    pub max_trees: usize,
    pub max_estimated_bytes: usize,
}

impl Default for TreeStoreConfig {
    fn default() -> Self {
        Self {
            max_trees: 128,
            max_estimated_bytes: 64 * 1024 * 1024,
        }
    }
}

/// Syntax-error span recorded inside a parsed CST snapshot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyntaxErrorSpan {
    pub start_byte: usize,
    pub end_byte: usize,
    pub start_line: usize,
    pub end_line: usize,
}

/// Metadata snapshot representing the latest parsed CST for a buffer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TreeSnapshotEntry {
    pub buffer_id: String,
    pub language: String,
    pub doc_version: u64,
    pub root_kind: String,
    pub node_count: usize,
    pub estimated_bytes: usize,
    pub last_parse_micros: u64,
    pub error_spans: Vec<SyntaxErrorSpan>,
    pub last_access_tick: u64,
}

impl TreeSnapshotEntry {
    /// Returns `true` when the CST contains any syntax error nodes.
    #[must_use]
    pub fn has_errors(&self) -> bool {
        !self.error_spans.is_empty()
    }
}

/// Operational statistics reported by [`TreeStore::stats`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TreeStoreStats {
    pub stored_trees: usize,
    pub total_estimated_bytes: usize,
    pub evictions: u64,
    pub stale_rejections: u64,
}

/// Bounded LRU-evicting store tracking parsed CST metadata per open buffer.
#[derive(Debug, Clone)]
pub struct TreeStore {
    config: TreeStoreConfig,
    entries: BTreeMap<String, TreeSnapshotEntry>,
    access_clock: u64,
    evictions: u64,
    stale_rejections: u64,
}

impl TreeStore {
    /// Initializes a bounded tree store.
    pub fn new(config: TreeStoreConfig) -> Result<Self> {
        if config.max_trees == 0 || config.max_estimated_bytes == 0 {
            return Err(EditorCoreError::InvalidState(
                "TreeStore limits must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            config,
            entries: BTreeMap::new(),
            access_clock: 0,
            evictions: 0,
            stale_rejections: 0,
        })
    }

    /// Stores a new parsed tree snapshot, rejecting regressions against newer versions.
    pub fn upsert(&mut self, mut entry: TreeSnapshotEntry) -> Result<bool> {
        if entry.buffer_id.trim().is_empty() || entry.language.trim().is_empty() {
            return Err(EditorCoreError::InvalidState(
                "tree snapshot buffer_id and language cannot be empty".to_owned(),
            ));
        }
        if entry.estimated_bytes > self.config.max_estimated_bytes {
            return Err(EditorCoreError::InvalidState(format!(
                "single tree ({} bytes) exceeds TreeStore byte budget ({})",
                entry.estimated_bytes, self.config.max_estimated_bytes
            )));
        }

        if let Some(existing) = self.entries.get(&entry.buffer_id) {
            if entry.doc_version < existing.doc_version {
                self.stale_rejections = self.stale_rejections.saturating_add(1);
                return Ok(false);
            }
        }

        self.access_clock = self.access_clock.saturating_add(1);
        entry.last_access_tick = self.access_clock;
        self.entries.insert(entry.buffer_id.clone(), entry);
        self.evict_until_within_budget();

        debug!(
            target: "editor_core",
            stored = self.entries.len(),
            total_bytes = self.total_bytes(),
            "updated TreeStore snapshot"
        );
        Ok(true)
    }

    /// Fetches a tree snapshot reference and refreshes its LRU recency tick.
    pub fn get_mut(&mut self, buffer_id: &str) -> Option<&TreeSnapshotEntry> {
        if !self.entries.contains_key(buffer_id) {
            return None;
        }
        self.access_clock = self.access_clock.saturating_add(1);
        let tick = self.access_clock;
        if let Some(entry) = self.entries.get_mut(buffer_id) {
            entry.last_access_tick = tick;
        }
        self.entries.get(buffer_id)
    }

    /// Checks whether the stored tree matches `current_doc_version`.
    #[must_use]
    pub fn is_up_to_date(&self, buffer_id: &str, current_doc_version: u64) -> bool {
        self.entries
            .get(buffer_id)
            .is_some_and(|e| e.doc_version == current_doc_version)
    }

    /// Removes a buffer's cached syntax tree upon buffer close.
    pub fn remove(&mut self, buffer_id: &str) -> bool {
        self.entries.remove(buffer_id).is_some()
    }

    /// Returns current store utilization and eviction counters.
    #[must_use]
    pub fn stats(&self) -> TreeStoreStats {
        TreeStoreStats {
            stored_trees: self.entries.len(),
            total_estimated_bytes: self.total_bytes(),
            evictions: self.evictions,
            stale_rejections: self.stale_rejections,
        }
    }

    fn total_bytes(&self) -> usize {
        self.entries.values().map(|e| e.estimated_bytes).sum()
    }

    fn evict_until_within_budget(&mut self) {
        while self.entries.len() > self.config.max_trees
            || self.total_bytes() > self.config.max_estimated_bytes
        {
            let oldest_key = self
                .entries
                .iter()
                .min_by_key(|(_, entry)| entry.last_access_tick)
                .map(|(k, _)| k.clone());

            match oldest_key {
                Some(key) => {
                    self.entries.remove(&key);
                    self.evictions = self.evictions.saturating_add(1);
                }
                None => break,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(id: &str, ver: u64, bytes: usize) -> TreeSnapshotEntry {
        TreeSnapshotEntry {
            buffer_id: id.to_owned(),
            language: "rust".to_owned(),
            doc_version: ver,
            root_kind: "source_file".to_owned(),
            node_count: 120,
            estimated_bytes: bytes,
            last_parse_micros: 800,
            error_spans: Vec::new(),
            last_access_tick: 0,
        }
    }

    #[test]
    fn enforces_lru_eviction_and_rejects_stale_versions() -> Result<()> {
        let mut store = TreeStore::new(TreeStoreConfig {
            max_trees: 2,
            max_estimated_bytes: 10_000,
        })?;

        assert!(store.upsert(snapshot("a.rs", 2, 1000))?);
        assert!(store.upsert(snapshot("b.rs", 1, 1000))?);
        // Touch a.rs so b.rs becomes the LRU victim.
        assert!(store.get_mut("a.rs").is_some());
        assert!(store.upsert(snapshot("c.rs", 1, 1000))?);

        assert!(!store.is_up_to_date("b.rs", 1));
        assert!(store.is_up_to_date("a.rs", 2));
        assert!(!store.upsert(snapshot("a.rs", 1, 1000))?);
        assert_eq!(store.stats().evictions, 1);
        assert_eq!(store.stats().stale_rejections, 1);
        Ok(())
    }
}
