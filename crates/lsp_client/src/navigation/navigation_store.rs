//! Module lsp_client::navigation::navigation_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NavigationStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NavigationStoreUnit {
    config: NavigationStoreConfig,
    active: bool,
}

impl NavigationStoreUnit {
    #[must_use]
    pub const fn new(config: NavigationStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
