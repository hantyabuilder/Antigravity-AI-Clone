//! Module terminal_pty::grid::grid_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for GridStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct GridStoreUnit {
    config: GridStoreConfig,
    active: bool,
}

impl GridStoreUnit {
    #[must_use]
    pub const fn new(config: GridStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
