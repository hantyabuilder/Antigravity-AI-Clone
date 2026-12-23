//! Module browser_subagent::ax_tree::ax_tree_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxTreeSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AxTreeSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AxTreeSchedulerUnit {
    config: AxTreeSchedulerConfig,
    active: bool,
}

impl AxTreeSchedulerUnit {
    #[must_use]
    pub const fn new(config: AxTreeSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
