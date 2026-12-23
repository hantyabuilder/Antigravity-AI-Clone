//! Module `editor_core::treesitter::parser_pool`.
//!
//! Domain responsibility: bounded per-language `tree-sitter` parser lease pool
//! tracking active parses, language grammar registration, cache/reuse hit
//! metrics, and safe RAII-free lease return handles.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use tracing::debug;

/// Supported language identifier keys managed by [`ParserPool`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LanguageId(pub String);

impl LanguageId {
    /// Creates a normalized lowercase language identifier.
    pub fn new(raw: &str) -> Result<Self> {
        let norm = raw.trim().to_ascii_lowercase();
        if norm.is_empty() {
            return Err(EditorCoreError::InvalidState(
                "language id must not be empty".to_owned(),
            ));
        }
        Ok(Self(norm))
    }

    /// Returns the normalized identifier string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Configuration caps governing [`ParserPool`] memory usage and concurrency.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParserPoolConfig {
    pub max_idle_per_language: usize,
    pub max_total_leases: usize,
    pub parse_timeout_micros: u64,
}

impl Default for ParserPoolConfig {
    fn default() -> Self {
        Self {
            max_idle_per_language: 4,
            max_total_leases: 32,
            parse_timeout_micros: 50_000,
        }
    }
}

/// Descriptor for a registered language grammar entry in the pool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GrammarRegistration {
    pub language: LanguageId,
    pub abi_version: u32,
    pub file_extensions: Vec<String>,
}

/// Lease handle returned when acquiring a parser slot from [`ParserPool`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParserLease {
    pub slot_id: u64,
    pub language: LanguageId,
    pub parse_timeout_micros: u64,
    pub reused_from_pool: bool,
}

/// Utilization metrics exposed by [`ParserPool::stats`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ParserPoolStats {
    pub registered_languages: usize,
    pub active_leases: usize,
    pub idle_slots: usize,
    pub total_acquires: u64,
    pub pool_hits: u64,
}

#[derive(Debug, Clone)]
struct LanguageBucket {
    registration: GrammarRegistration,
    idle_slot_ids: Vec<u64>,
    active_count: usize,
}

/// Bounded lease pool coordinating multi-language `tree-sitter` parser instances.
#[derive(Debug, Clone)]
pub struct ParserPool {
    config: ParserPoolConfig,
    buckets: BTreeMap<LanguageId, LanguageBucket>,
    active_slots: BTreeMap<u64, LanguageId>,
    next_slot_id: u64,
    total_acquires: u64,
    pool_hits: u64,
}

impl ParserPool {
    /// Initializes a parser pool with validated capacity bounds.
    pub fn new(config: ParserPoolConfig) -> Result<Self> {
        if config.max_idle_per_language == 0 || config.max_total_leases == 0 {
            return Err(EditorCoreError::InvalidState(
                "parser pool limits must be greater than zero".to_owned(),
            ));
        }
        debug!(
            target: "editor_core",
            max_leases = config.max_total_leases,
            "initialized ParserPool"
        );
        Ok(Self {
            config,
            buckets: BTreeMap::new(),
            active_slots: BTreeMap::new(),
            next_slot_id: 1,
            total_acquires: 0,
            pool_hits: 0,
        })
    }

    /// Registers a language grammar and validates its tree-sitter ABI compatibility.
    pub fn register_language(
        &mut self,
        language: &str,
        abi_version: u32,
        file_extensions: Vec<String>,
    ) -> Result<LanguageId> {
        let lang = LanguageId::new(language)?;
        if !(tree_sitter::MIN_COMPATIBLE_LANGUAGE_VERSION..=tree_sitter::LANGUAGE_VERSION)
            .contains(&(abi_version as usize))
        {
            return Err(EditorCoreError::Protocol(format!(
                "grammar '{}' ABI {} outside supported range {}..={}",
                lang.as_str(),
                abi_version,
                tree_sitter::MIN_COMPATIBLE_LANGUAGE_VERSION,
                tree_sitter::LANGUAGE_VERSION
            )));
        }
        self.buckets.entry(lang.clone()).or_insert_with(|| LanguageBucket {
            registration: GrammarRegistration {
                language: lang.clone(),
                abi_version,
                file_extensions,
            },
            idle_slot_ids: Vec::new(),
            active_count: 0,
        });
        Ok(lang)
    }

    /// Acquires a parser lease for `language`, reusing an idle slot when available.
    pub fn acquire(&mut self, language: &str) -> Result<ParserLease> {
        if self.active_slots.len() >= self.config.max_total_leases {
            return Err(EditorCoreError::InvalidState(format!(
                "parser pool active leases reached limit ({})",
                self.config.max_total_leases
            )));
        }
        let lang = LanguageId::new(language)?;
        let bucket = self
            .buckets
            .get_mut(&lang)
            .ok_or_else(|| EditorCoreError::NotFound(format!("grammar '{}'", lang.as_str())))?;

        self.total_acquires = self.total_acquires.saturating_add(1);
        let (slot_id, reused) = if let Some(idle_id) = bucket.idle_slot_ids.pop() {
            self.pool_hits = self.pool_hits.saturating_add(1);
            (idle_id, true)
        } else {
            let id = self.next_slot_id;
            self.next_slot_id = self.next_slot_id.saturating_add(1);
            (id, false)
        };

        bucket.active_count = bucket.active_count.saturating_add(1);
        self.active_slots.insert(slot_id, lang.clone());

        Ok(ParserLease {
            slot_id,
            language: lang,
            parse_timeout_micros: self.config.parse_timeout_micros,
            reused_from_pool: reused,
        })
    }

    /// Returns a parser lease to the pool or drops it if the idle cap is full.
    pub fn release(&mut self, lease: ParserLease) -> Result<()> {
        let registered_lang = self
            .active_slots
            .remove(&lease.slot_id)
            .ok_or_else(|| EditorCoreError::NotFound(format!("parser lease {}", lease.slot_id)))?;
        if let Some(bucket) = self.buckets.get_mut(&registered_lang) {
            bucket.active_count = bucket.active_count.saturating_sub(1);
            if bucket.idle_slot_ids.len() < self.config.max_idle_per_language {
                bucket.idle_slot_ids.push(lease.slot_id);
            }
        }
        Ok(())
    }

    /// Resolves a registered language from a file extension (e.g. `"rs"`).
    #[must_use]
    pub fn language_for_extension(&self, ext: &str) -> Option<&LanguageId> {
        let clean = ext.trim().trim_start_matches('.').to_ascii_lowercase();
        for bucket in self.buckets.values() {
            if bucket
                .registration
                .file_extensions
                .iter()
                .any(|e| e.eq_ignore_ascii_case(&clean))
            {
                return Some(&bucket.registration.language);
            }
        }
        None
    }

    /// Returns utilization statistics for diagnostics and telemetry.
    #[must_use]
    pub fn stats(&self) -> ParserPoolStats {
        let idle_slots: usize = self.buckets.values().map(|b| b.idle_slot_ids.len()).sum();
        ParserPoolStats {
            registered_languages: self.buckets.len(),
            active_leases: self.active_slots.len(),
            idle_slots,
            total_acquires: self.total_acquires,
            pool_hits: self.pool_hits,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acquires_reuses_and_validates_abi() -> Result<()> {
        let mut pool = ParserPool::new(ParserPoolConfig::default())?;
        let abi = tree_sitter::LANGUAGE_VERSION as u32;
        pool.register_language("rust", abi, vec!["rs".to_owned()])?;
        assert!(pool.register_language("bad", 1, vec![]).is_err());
        assert_eq!(
            pool.language_for_extension(".rs").map(LanguageId::as_str),
            Some("rust")
        );

        let l1 = pool.acquire("rust")?;
        assert!(!l1.reused_from_pool);
        pool.release(l1)?;

        let l2 = pool.acquire("rust")?;
        assert!(l2.reused_from_pool);
        assert_eq!(pool.stats().pool_hits, 1);
        Ok(())
    }
}
