//! Module browser_subagent::chromium::chromium_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChromiumStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ChromiumStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ChromiumStoreUnit {
    config: ChromiumStoreConfig,
    active: bool,
}

impl ChromiumStoreUnit {
    #[must_use]
    pub const fn new(config: ChromiumStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
