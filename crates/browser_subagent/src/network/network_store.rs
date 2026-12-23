//! Module browser_subagent::network::network_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NetworkStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NetworkStoreUnit {
    config: NetworkStoreConfig,
    active: bool,
}

impl NetworkStoreUnit {
    #[must_use]
    pub const fn new(config: NetworkStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
