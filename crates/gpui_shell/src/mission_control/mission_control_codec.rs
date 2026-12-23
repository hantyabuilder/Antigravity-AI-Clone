//! Module gpui_shell::mission_control::mission_control_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlCodecUnit {
    config: MissionControlCodecConfig,
    active: bool,
}

impl MissionControlCodecUnit {
    #[must_use]
    pub const fn new(config: MissionControlCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
