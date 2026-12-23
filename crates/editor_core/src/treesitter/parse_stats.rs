//! Module editor_core::treesitter::parse_stats.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParseStatsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ParseStatsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ParseStatsUnit {
    config: ParseStatsConfig,
    active: bool,
}

impl ParseStatsUnit {
    #[must_use]
    pub const fn new(config: ParseStatsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
