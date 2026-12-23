//! Module terminal_pty::grid::grid_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for GridCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct GridCacheUnit {
    config: GridCacheConfig,
    active: bool,
}

impl GridCacheUnit {
    #[must_use]
    pub const fn new(config: GridCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
