//! Module browser_subagent::ax_tree::ax_tree_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxTreeCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AxTreeCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AxTreeCacheUnit {
    config: AxTreeCacheConfig,
    active: bool,
}

impl AxTreeCacheUnit {
    #[must_use]
    pub const fn new(config: AxTreeCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
