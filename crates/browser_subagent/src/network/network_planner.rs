//! Module browser_subagent::network::network_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NetworkPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NetworkPlannerUnit {
    config: NetworkPlannerConfig,
    active: bool,
}

impl NetworkPlannerUnit {
    #[must_use]
    pub const fn new(config: NetworkPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
