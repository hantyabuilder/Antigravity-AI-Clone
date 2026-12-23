//! Module terminal_pty::grid::grid_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for GridDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct GridDispatcherUnit {
    config: GridDispatcherConfig,
    active: bool,
}

impl GridDispatcherUnit {
    #[must_use]
    pub const fn new(config: GridDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
