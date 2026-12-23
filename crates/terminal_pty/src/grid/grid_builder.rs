//! Module terminal_pty::grid::grid_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for GridBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct GridBuilderUnit {
    config: GridBuilderConfig,
    active: bool,
}

impl GridBuilderUnit {
    #[must_use]
    pub const fn new(config: GridBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
