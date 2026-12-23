//! Module agent_orchestrator::architect::architect_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArchitectPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArchitectPlannerUnit {
    config: ArchitectPlannerConfig,
    active: bool,
}

impl ArchitectPlannerUnit {
    #[must_use]
    pub const fn new(config: ArchitectPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
