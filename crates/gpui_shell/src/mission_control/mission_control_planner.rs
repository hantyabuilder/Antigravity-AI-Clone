//! Module gpui_shell::mission_control::mission_control_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlPlannerUnit {
    config: MissionControlPlannerConfig,
    active: bool,
}

impl MissionControlPlannerUnit {
    #[must_use]
    pub const fn new(config: MissionControlPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
