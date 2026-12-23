//! Module git_vcs_engine::history::history_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HistoryCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HistoryCacheUnit {
    config: HistoryCacheConfig,
    active: bool,
}

impl HistoryCacheUnit {
    #[must_use]
    pub const fn new(config: HistoryCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
