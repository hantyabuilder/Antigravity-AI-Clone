//! Module terminal_pty::osc133::osc133_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Osc133SchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Osc133SchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Osc133SchedulerUnit {
    config: Osc133SchedulerConfig,
    active: bool,
}

impl Osc133SchedulerUnit {
    #[must_use]
    pub const fn new(config: Osc133SchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
