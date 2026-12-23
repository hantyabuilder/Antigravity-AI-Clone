//! Module gpui_shell::mission_control::mission_control_policy.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlPolicyConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlPolicyConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlPolicyUnit {
    config: MissionControlPolicyConfig,
    active: bool,
}

impl MissionControlPolicyUnit {
    #[must_use]
    pub const fn new(config: MissionControlPolicyConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
