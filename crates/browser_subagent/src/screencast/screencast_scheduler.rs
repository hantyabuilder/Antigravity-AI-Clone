//! Module browser_subagent::screencast::screencast_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ScreencastSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ScreencastSchedulerUnit {
    config: ScreencastSchedulerConfig,
    active: bool,
}

impl ScreencastSchedulerUnit {
    #[must_use]
    pub const fn new(config: ScreencastSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
