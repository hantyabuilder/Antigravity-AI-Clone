//! Module editor_core::btree::rebalance.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RebalanceConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RebalanceConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RebalanceUnit {
    config: RebalanceConfig,
    active: bool,
}

impl RebalanceUnit {
    #[must_use]
    pub const fn new(config: RebalanceConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
