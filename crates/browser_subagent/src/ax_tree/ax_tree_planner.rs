//! Module browser_subagent::ax_tree::ax_tree_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxTreePlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AxTreePlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AxTreePlannerUnit {
    config: AxTreePlannerConfig,
    active: bool,
}

impl AxTreePlannerUnit {
    #[must_use]
    pub const fn new(config: AxTreePlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
