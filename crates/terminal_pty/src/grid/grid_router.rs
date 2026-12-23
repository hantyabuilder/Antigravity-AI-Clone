//! Module terminal_pty::grid::grid_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for GridRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct GridRouterUnit {
    config: GridRouterConfig,
    active: bool,
}

impl GridRouterUnit {
    #[must_use]
    pub const fn new(config: GridRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
