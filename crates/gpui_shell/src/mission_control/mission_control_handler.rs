//! Module gpui_shell::mission_control::mission_control_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlHandlerUnit {
    config: MissionControlHandlerConfig,
    active: bool,
}

impl MissionControlHandlerUnit {
    #[must_use]
    pub const fn new(config: MissionControlHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
