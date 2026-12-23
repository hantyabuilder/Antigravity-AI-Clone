//! Module lsp_client::navigation::navigation_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NavigationPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NavigationPlannerUnit {
    config: NavigationPlannerConfig,
    active: bool,
}

impl NavigationPlannerUnit {
    #[must_use]
    pub const fn new(config: NavigationPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
