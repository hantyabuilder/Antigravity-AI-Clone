//! Module gpui_shell::window::window_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WindowSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WindowSchedulerUnit {
    config: WindowSchedulerConfig,
    active: bool,
}

impl WindowSchedulerUnit {
    #[must_use]
    pub const fn new(config: WindowSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
