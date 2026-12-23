//! Module gpui_shell::elements::elements_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsSchedulerUnit {
    config: ElementsSchedulerConfig,
    active: bool,
}

impl ElementsSchedulerUnit {
    #[must_use]
    pub const fn new(config: ElementsSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
