//! Module editor_core::treesitter::changed_ranges.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChangedRangesConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ChangedRangesConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ChangedRangesUnit {
    config: ChangedRangesConfig,
    active: bool,
}

impl ChangedRangesUnit {
    #[must_use]
    pub const fn new(config: ChangedRangesConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
