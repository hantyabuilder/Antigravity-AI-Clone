//! Module gpui_shell::mission_control::mission_control_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlValidatorUnit {
    config: MissionControlValidatorConfig,
    active: bool,
}

impl MissionControlValidatorUnit {
    #[must_use]
    pub const fn new(config: MissionControlValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
