//! Module codebase_intelligence::repomap::repomap_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepomapRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepomapRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepomapRegistryUnit {
    config: RepomapRegistryConfig,
    active: bool,
}

impl RepomapRegistryUnit {
    #[must_use]
    pub const fn new(config: RepomapRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
