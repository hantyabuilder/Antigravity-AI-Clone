//! Module gpui_shell::shaders::shaders_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadersSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShadersSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShadersSchedulerUnit {
    config: ShadersSchedulerConfig,
    active: bool,
}

impl ShadersSchedulerUnit {
    #[must_use]
    pub const fn new(config: ShadersSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
