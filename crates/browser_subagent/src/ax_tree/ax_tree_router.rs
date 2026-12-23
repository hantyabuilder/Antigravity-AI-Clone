//! Module browser_subagent::ax_tree::ax_tree_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxTreeRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AxTreeRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AxTreeRouterUnit {
    config: AxTreeRouterConfig,
    active: bool,
}

impl AxTreeRouterUnit {
    #[must_use]
    pub const fn new(config: AxTreeRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
