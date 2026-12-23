//! Module git_vcs_engine::diff_engine::diff_engine_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffEngineRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiffEngineRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiffEngineRegistryUnit {
    config: DiffEngineRegistryConfig,
    active: bool,
}

impl DiffEngineRegistryUnit {
    #[must_use]
    pub const fn new(config: DiffEngineRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
