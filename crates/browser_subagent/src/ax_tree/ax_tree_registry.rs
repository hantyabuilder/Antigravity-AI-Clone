//! Module browser_subagent::ax_tree::ax_tree_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxTreeRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AxTreeRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AxTreeRegistryUnit {
    config: AxTreeRegistryConfig,
    active: bool,
}

impl AxTreeRegistryUnit {
    #[must_use]
    pub const fn new(config: AxTreeRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
