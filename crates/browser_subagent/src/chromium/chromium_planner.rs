//! Module browser_subagent::chromium::chromium_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChromiumPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ChromiumPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ChromiumPlannerUnit {
    config: ChromiumPlannerConfig,
    active: bool,
}

impl ChromiumPlannerUnit {
    #[must_use]
    pub const fn new(config: ChromiumPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
