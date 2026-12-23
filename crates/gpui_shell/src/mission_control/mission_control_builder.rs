//! Module gpui_shell::mission_control::mission_control_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlBuilderUnit {
    config: MissionControlBuilderConfig,
    active: bool,
}

impl MissionControlBuilderUnit {
    #[must_use]
    pub const fn new(config: MissionControlBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
