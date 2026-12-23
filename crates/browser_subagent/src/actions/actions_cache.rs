//! Module browser_subagent::actions::actions_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ActionsCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ActionsCacheUnit {
    config: ActionsCacheConfig,
    active: bool,
}

impl ActionsCacheUnit {
    #[must_use]
    pub const fn new(config: ActionsCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
