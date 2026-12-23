//! Module security_sandbox::os_sandbox::os_sandbox_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OsSandboxRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for OsSandboxRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct OsSandboxRegistryUnit {
    config: OsSandboxRegistryConfig,
    active: bool,
}

impl OsSandboxRegistryUnit {
    #[must_use]
    pub const fn new(config: OsSandboxRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
