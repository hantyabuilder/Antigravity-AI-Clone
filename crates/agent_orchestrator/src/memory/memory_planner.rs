//! Module agent_orchestrator::memory::memory_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MemoryPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MemoryPlannerUnit {
    config: MemoryPlannerConfig,
    active: bool,
}

impl MemoryPlannerUnit {
    #[must_use]
    pub const fn new(config: MemoryPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
