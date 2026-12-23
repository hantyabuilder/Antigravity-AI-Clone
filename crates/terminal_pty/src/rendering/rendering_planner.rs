//! Module terminal_pty::rendering::rendering_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderingPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RenderingPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RenderingPlannerUnit {
    config: RenderingPlannerConfig,
    active: bool,
}

impl RenderingPlannerUnit {
    #[must_use]
    pub const fn new(config: RenderingPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
