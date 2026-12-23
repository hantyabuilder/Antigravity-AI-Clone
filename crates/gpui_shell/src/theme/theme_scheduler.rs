//! Module gpui_shell::theme::theme_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThemeSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeSchedulerUnit {
    config: ThemeSchedulerConfig,
    active: bool,
}

impl ThemeSchedulerUnit {
    #[must_use]
    pub const fn new(config: ThemeSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
