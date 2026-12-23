//! Module editor_core::rope::rope_stats.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RopeStatsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RopeStatsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RopeStatsUnit {
    config: RopeStatsConfig,
    active: bool,
}

impl RopeStatsUnit {
    #[must_use]
    pub const fn new(config: RopeStatsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
