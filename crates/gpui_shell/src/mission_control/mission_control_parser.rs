//! Module gpui_shell::mission_control::mission_control_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlParserUnit {
    config: MissionControlParserConfig,
    active: bool,
}

impl MissionControlParserUnit {
    #[must_use]
    pub const fn new(config: MissionControlParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
