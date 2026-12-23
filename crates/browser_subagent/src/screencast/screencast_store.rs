//! Module browser_subagent::screencast::screencast_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ScreencastStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ScreencastStoreUnit {
    config: ScreencastStoreConfig,
    active: bool,
}

impl ScreencastStoreUnit {
    #[must_use]
    pub const fn new(config: ScreencastStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
