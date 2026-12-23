//! Module lsp_client::navigation::navigation_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NavigationRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NavigationRegistryUnit {
    config: NavigationRegistryConfig,
    active: bool,
}

impl NavigationRegistryUnit {
    #[must_use]
    pub const fn new(config: NavigationRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
