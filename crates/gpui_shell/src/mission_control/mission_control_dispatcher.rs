//! Module gpui_shell::mission_control::mission_control_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlDispatcherUnit {
    config: MissionControlDispatcherConfig,
    active: bool,
}

impl MissionControlDispatcherUnit {
    #[must_use]
    pub const fn new(config: MissionControlDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
