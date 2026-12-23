//! Module gpui_shell::mission_control::mission_control_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlRouterUnit {
    config: MissionControlRouterConfig,
    active: bool,
}

impl MissionControlRouterUnit {
    #[must_use]
    pub const fn new(config: MissionControlRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
