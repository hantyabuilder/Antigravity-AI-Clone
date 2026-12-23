//! Module browser_subagent::ax_tree::ax_tree_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxTreeBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AxTreeBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AxTreeBuilderUnit {
    config: AxTreeBuilderConfig,
    active: bool,
}

impl AxTreeBuilderUnit {
    #[must_use]
    pub const fn new(config: AxTreeBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
