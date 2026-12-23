//! Module browser_subagent::actions::actions_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ActionsSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ActionsSchedulerUnit {
    config: ActionsSchedulerConfig,
    active: bool,
}

impl ActionsSchedulerUnit {
    #[must_use]
    pub const fn new(config: ActionsSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
