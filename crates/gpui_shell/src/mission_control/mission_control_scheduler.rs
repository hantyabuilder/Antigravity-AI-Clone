//! Module gpui_shell::mission_control::mission_control_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlSchedulerUnit {
    config: MissionControlSchedulerConfig,
    active: bool,
}

impl MissionControlSchedulerUnit {
    #[must_use]
    pub const fn new(config: MissionControlSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
