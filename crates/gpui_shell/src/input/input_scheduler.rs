//! Module gpui_shell::input::input_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputSchedulerUnit {
    config: InputSchedulerConfig,
    active: bool,
}

impl InputSchedulerUnit {
    #[must_use]
    pub const fn new(config: InputSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
