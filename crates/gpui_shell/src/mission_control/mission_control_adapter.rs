//! Module gpui_shell::mission_control::mission_control_adapter.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlAdapterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlAdapterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlAdapterUnit {
    config: MissionControlAdapterConfig,
    active: bool,
}

impl MissionControlAdapterUnit {
    #[must_use]
    pub const fn new(config: MissionControlAdapterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
