//! Module lsp_client::lifecycle::lifecycle_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LifecycleRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LifecycleRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LifecycleRegistryUnit {
    config: LifecycleRegistryConfig,
    active: bool,
}

impl LifecycleRegistryUnit {
    #[must_use]
    pub const fn new(config: LifecycleRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
