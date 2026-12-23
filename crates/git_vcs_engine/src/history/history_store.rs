//! Module git_vcs_engine::history::history_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HistoryStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HistoryStoreUnit {
    config: HistoryStoreConfig,
    active: bool,
}

impl HistoryStoreUnit {
    #[must_use]
    pub const fn new(config: HistoryStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
