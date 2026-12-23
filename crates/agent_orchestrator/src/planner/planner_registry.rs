//! Module agent_orchestrator::planner::planner_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerRegistryUnit {
    config: PlannerRegistryConfig,
    active: bool,
}

impl PlannerRegistryUnit {
    #[must_use]
    pub const fn new(config: PlannerRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
