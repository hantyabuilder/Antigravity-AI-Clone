//! Module agent_orchestrator::planner::planner_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerWatcherUnit {
    config: PlannerWatcherConfig,
    active: bool,
}

impl PlannerWatcherUnit {
    #[must_use]
    pub const fn new(config: PlannerWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
