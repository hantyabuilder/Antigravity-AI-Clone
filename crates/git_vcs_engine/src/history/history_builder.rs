//! Module git_vcs_engine::history::history_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HistoryBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HistoryBuilderUnit {
    config: HistoryBuilderConfig,
    active: bool,
}

impl HistoryBuilderUnit {
    #[must_use]
    pub const fn new(config: HistoryBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
