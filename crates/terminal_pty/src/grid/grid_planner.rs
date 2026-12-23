//! Module terminal_pty::grid::grid_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GridPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for GridPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct GridPlannerUnit {
    config: GridPlannerConfig,
    active: bool,
}

impl GridPlannerUnit {
    #[must_use]
    pub const fn new(config: GridPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
