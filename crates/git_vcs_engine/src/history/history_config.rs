//! Module git_vcs_engine::history::history_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HistoryConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HistoryConfigUnit {
    config: HistoryConfigConfig,
    active: bool,
}

impl HistoryConfigUnit {
    #[must_use]
    pub const fn new(config: HistoryConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
