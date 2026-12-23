//! Module `agent_orchestrator::memory::memory_state`.
//!
//! Domain responsibility: episodic/semantic project memory occupancy, retention
//! pressure classification, eviction counters, and prompt-injection watermarks.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};
use crate::memory::memory_config::MemoryConfig;
use crate::memory::memory_types::MemorySource;

/// Memory store pressure level triggering background pruning or compaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryPressure {
    #[default]
    Low,
    Moderate,
    High,
}

/// Live occupancy and pruning telemetry for [`crate::memory::memory_engine::MemoryEngine`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryState {
    pub total_entries: usize,
    pub max_entries: usize,
    pub counts_by_source: BTreeMap<String, usize>,
    pub evicted_total: u64,
    pub last_injected_tokens: usize,
    pub pressure: MemoryPressure,
}

impl MemoryState {
    /// Initializes memory occupancy state bounded by `config.max_stored_entries`.
    pub fn from_config(config: &MemoryConfig) -> Result<Self> {
        if config.max_stored_entries == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "memory max_stored_entries must be >= 1".to_owned(),
            ));
        }

        Ok(Self {
            total_entries: 0,
            max_entries: config.max_stored_entries,
            counts_by_source: BTreeMap::new(),
            evicted_total: 0,
            last_injected_tokens: 0,
            pressure: MemoryPressure::Low,
        })
    }

    /// Updates entry tallies after storing one fact from `source`.
    pub fn record_insert(&mut self, source: MemorySource) {
        self.total_entries = self.total_entries.saturating_add(1);
        let key = format!("{source:?}");
        let entry = self.counts_by_source.entry(key).or_insert(0);
        *entry = entry.saturating_add(1);
        self.recompute_pressure();
    }

    /// Records eviction of `count` stale or low-salience entries.
    pub fn record_eviction(&mut self, count: usize) {
        self.total_entries = self.total_entries.saturating_sub(count);
        self.evicted_total = self.evicted_total.saturating_add(count as u64);
        self.recompute_pressure();
    }

    fn recompute_pressure(&mut self) {
        let pct = self.total_entries.saturating_mul(100) / self.max_entries.max(1);
        self.pressure = if pct >= 85 {
            MemoryPressure::High
        } else if pct >= 60 {
            MemoryPressure::Moderate
        } else {
            MemoryPressure::Low
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_pressure_thresholds_on_insert_and_eviction() {
        let mut cfg = MemoryConfig::default();
        cfg.max_stored_entries = 10;
        let mut st = MemoryState::from_config(&cfg).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            for _ in 0..9 {
                state.record_insert(MemorySource::UserPreference);
            }
            assert_eq!(state.pressure, MemoryPressure::High);
            state.record_eviction(6);
            assert_eq!(state.pressure, MemoryPressure::Low);
        }
    }
}
