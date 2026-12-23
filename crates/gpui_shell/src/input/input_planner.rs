//! Module gpui_shell::input::input_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputPlannerUnit {
    config: InputPlannerConfig,
    active: bool,
}

impl InputPlannerUnit {
    #[must_use]
    pub const fn new(config: InputPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
