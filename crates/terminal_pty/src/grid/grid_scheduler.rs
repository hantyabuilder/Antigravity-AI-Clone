//! Module terminal_pty::grid::grid_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for GridSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct GridSchedulerUnit {
    config: GridSchedulerConfig,
    active: bool,
}

impl GridSchedulerUnit {
    #[must_use]
    pub const fn new(config: GridSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
