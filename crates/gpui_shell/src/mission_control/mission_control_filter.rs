//! Module gpui_shell::mission_control::mission_control_filter.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlFilterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlFilterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlFilterUnit {
    config: MissionControlFilterConfig,
    active: bool,
}

impl MissionControlFilterUnit {
    #[must_use]
    pub const fn new(config: MissionControlFilterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
