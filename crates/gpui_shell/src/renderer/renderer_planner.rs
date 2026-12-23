//! Module gpui_shell::renderer::renderer_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererPlannerUnit {
    config: RendererPlannerConfig,
    active: bool,
}

impl RendererPlannerUnit {
    #[must_use]
    pub const fn new(config: RendererPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
