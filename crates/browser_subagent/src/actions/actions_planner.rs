//! Module browser_subagent::actions::actions_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ActionsPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ActionsPlannerUnit {
    config: ActionsPlannerConfig,
    active: bool,
}

impl ActionsPlannerUnit {
    #[must_use]
    pub const fn new(config: ActionsPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
