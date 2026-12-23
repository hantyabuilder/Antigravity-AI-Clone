//! Module terminal_pty::grid::grid_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for GridRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct GridRegistryUnit {
    config: GridRegistryConfig,
    active: bool,
}

impl GridRegistryUnit {
    #[must_use]
    pub const fn new(config: GridRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
