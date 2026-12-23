//! Module editor_core::treesitter::included_ranges.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IncludedRangesConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IncludedRangesConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IncludedRangesUnit {
    config: IncludedRangesConfig,
    active: bool,
}

impl IncludedRangesUnit {
    #[must_use]
    pub const fn new(config: IncludedRangesConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
