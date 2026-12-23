//! Module git_vcs_engine::history::history_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HistoryRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HistoryRegistryUnit {
    config: HistoryRegistryConfig,
    active: bool,
}

impl HistoryRegistryUnit {
    #[must_use]
    pub const fn new(config: HistoryRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
