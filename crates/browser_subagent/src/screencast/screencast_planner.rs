//! Module browser_subagent::screencast::screencast_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ScreencastPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ScreencastPlannerUnit {
    config: ScreencastPlannerConfig,
    active: bool,
}

impl ScreencastPlannerUnit {
    #[must_use]
    pub const fn new(config: ScreencastPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
