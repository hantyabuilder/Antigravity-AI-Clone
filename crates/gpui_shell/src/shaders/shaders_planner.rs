//! Module gpui_shell::shaders::shaders_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadersPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShadersPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShadersPlannerUnit {
    config: ShadersPlannerConfig,
    active: bool,
}

impl ShadersPlannerUnit {
    #[must_use]
    pub const fn new(config: ShadersPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
