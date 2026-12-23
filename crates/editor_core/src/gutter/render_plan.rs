//! Module editor_core::gutter::render_plan.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderPlanConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RenderPlanConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RenderPlanUnit {
    config: RenderPlanConfig,
    active: bool,
}

impl RenderPlanUnit {
    #[must_use]
    pub const fn new(config: RenderPlanConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
