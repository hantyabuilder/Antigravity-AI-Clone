//! Module browser_subagent::ax_tree::ax_tree_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxTreeDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AxTreeDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AxTreeDispatcherUnit {
    config: AxTreeDispatcherConfig,
    active: bool,
}

impl AxTreeDispatcherUnit {
    #[must_use]
    pub const fn new(config: AxTreeDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
