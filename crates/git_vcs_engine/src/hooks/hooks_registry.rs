//! Module git_vcs_engine::hooks::hooks_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HooksRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HooksRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HooksRegistryUnit {
    config: HooksRegistryConfig,
    active: bool,
}

impl HooksRegistryUnit {
    #[must_use]
    pub const fn new(config: HooksRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
