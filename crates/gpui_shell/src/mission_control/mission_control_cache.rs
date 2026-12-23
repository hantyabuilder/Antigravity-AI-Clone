//! Module gpui_shell::mission_control::mission_control_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlCacheUnit {
    config: MissionControlCacheConfig,
    active: bool,
}

impl MissionControlCacheUnit {
    #[must_use]
    pub const fn new(config: MissionControlCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
