//! Module editor_core::search::history_ring.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryRingConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HistoryRingConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HistoryRingUnit {
    config: HistoryRingConfig,
    active: bool,
}

impl HistoryRingUnit {
    #[must_use]
    pub const fn new(config: HistoryRingConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
