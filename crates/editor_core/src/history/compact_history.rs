//! Module editor_core::history::compact_history.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompactHistoryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CompactHistoryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CompactHistoryUnit {
    config: CompactHistoryConfig,
    active: bool,
}

impl CompactHistoryUnit {
    #[must_use]
    pub const fn new(config: CompactHistoryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
