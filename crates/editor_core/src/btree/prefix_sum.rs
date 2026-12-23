//! Module editor_core::btree::prefix_sum.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrefixSumConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PrefixSumConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PrefixSumUnit {
    config: PrefixSumConfig,
    active: bool,
}

impl PrefixSumUnit {
    #[must_use]
    pub const fn new(config: PrefixSumConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
