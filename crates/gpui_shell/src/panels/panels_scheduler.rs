//! Module gpui_shell::panels::panels_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsSchedulerUnit {
    config: PanelsSchedulerConfig,
    active: bool,
}

impl PanelsSchedulerUnit {
    #[must_use]
    pub const fn new(config: PanelsSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
