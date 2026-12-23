//! Module git_vcs_engine::history::history_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HistoryStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HistoryStateUnit {
    config: HistoryStateConfig,
    active: bool,
}

impl HistoryStateUnit {
    #[must_use]
    pub const fn new(config: HistoryStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
