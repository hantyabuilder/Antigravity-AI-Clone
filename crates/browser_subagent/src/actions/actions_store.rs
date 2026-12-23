//! Module browser_subagent::actions::actions_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionsStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ActionsStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ActionsStoreUnit {
    config: ActionsStoreConfig,
    active: bool,
}

impl ActionsStoreUnit {
    #[must_use]
    pub const fn new(config: ActionsStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
