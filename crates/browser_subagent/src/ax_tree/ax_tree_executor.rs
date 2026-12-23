//! Module browser_subagent::ax_tree::ax_tree_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxTreeExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AxTreeExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AxTreeExecutorUnit {
    config: AxTreeExecutorConfig,
    active: bool,
}

impl AxTreeExecutorUnit {
    #[must_use]
    pub const fn new(config: AxTreeExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
