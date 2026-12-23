//! Module gpui_shell::mission_control::mission_control_metrics.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlMetricsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlMetricsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlMetricsUnit {
    config: MissionControlMetricsConfig,
    active: bool,
}

impl MissionControlMetricsUnit {
    #[must_use]
    pub const fn new(config: MissionControlMetricsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
