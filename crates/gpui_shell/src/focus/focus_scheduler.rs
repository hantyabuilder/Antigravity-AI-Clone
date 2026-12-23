//! Module gpui_shell::focus::focus_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FocusSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FocusSchedulerUnit {
    config: FocusSchedulerConfig,
    active: bool,
}

impl FocusSchedulerUnit {
    #[must_use]
    pub const fn new(config: FocusSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
