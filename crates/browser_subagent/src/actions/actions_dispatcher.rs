//! Module browser_subagent::actions::actions_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ActionsDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ActionsDispatcherUnit {
    config: ActionsDispatcherConfig,
    active: bool,
}

impl ActionsDispatcherUnit {
    #[must_use]
    pub const fn new(config: ActionsDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
