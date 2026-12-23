//! Module gpui_shell::mission_control::mission_control_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlExecutorUnit {
    config: MissionControlExecutorConfig,
    active: bool,
}

impl MissionControlExecutorUnit {
    #[must_use]
    pub const fn new(config: MissionControlExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
