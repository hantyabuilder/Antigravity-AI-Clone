//! Module gpui_shell::mission_control::mission_control_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlStoreUnit {
    config: MissionControlStoreConfig,
    active: bool,
}

impl MissionControlStoreUnit {
    #[must_use]
    pub const fn new(config: MissionControlStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
