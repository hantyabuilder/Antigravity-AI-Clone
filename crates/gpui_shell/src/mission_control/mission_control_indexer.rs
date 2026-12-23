//! Module gpui_shell::mission_control::mission_control_indexer.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlIndexerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlIndexerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlIndexerUnit {
    config: MissionControlIndexerConfig,
    active: bool,
}

impl MissionControlIndexerUnit {
    #[must_use]
    pub const fn new(config: MissionControlIndexerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
