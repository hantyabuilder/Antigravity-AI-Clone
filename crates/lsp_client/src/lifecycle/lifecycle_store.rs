//! Module lsp_client::lifecycle::lifecycle_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifecycleStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LifecycleStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LifecycleStoreUnit {
    config: LifecycleStoreConfig,
    active: bool,
}

impl LifecycleStoreUnit {
    #[must_use]
    pub const fn new(config: LifecycleStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
