//! Module terminal_pty::osc133::osc133_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Osc133RegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Osc133RegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Osc133RegistryUnit {
    config: Osc133RegistryConfig,
    active: bool,
}

impl Osc133RegistryUnit {
    #[must_use]
    pub const fn new(config: Osc133RegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
