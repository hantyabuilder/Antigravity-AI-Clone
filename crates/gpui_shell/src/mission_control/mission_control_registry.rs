//! Module gpui_shell::mission_control::mission_control_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlRegistryUnit {
    config: MissionControlRegistryConfig,
    active: bool,
}

impl MissionControlRegistryUnit {
    #[must_use]
    pub const fn new(config: MissionControlRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
