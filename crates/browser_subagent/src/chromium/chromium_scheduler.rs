//! Module browser_subagent::chromium::chromium_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChromiumSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ChromiumSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ChromiumSchedulerUnit {
    config: ChromiumSchedulerConfig,
    active: bool,
}

impl ChromiumSchedulerUnit {
    #[must_use]
    pub const fn new(config: ChromiumSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
