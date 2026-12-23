//! Module browser_subagent::actions::actions_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ActionsExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ActionsExecutorUnit {
    config: ActionsExecutorConfig,
    active: bool,
}

impl ActionsExecutorUnit {
    #[must_use]
    pub const fn new(config: ActionsExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
