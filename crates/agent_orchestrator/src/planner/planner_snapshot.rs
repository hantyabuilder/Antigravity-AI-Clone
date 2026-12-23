//! Module agent_orchestrator::planner::planner_snapshot.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannerSnapshotConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PlannerSnapshotConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PlannerSnapshotUnit {
    config: PlannerSnapshotConfig,
    active: bool,
}

impl PlannerSnapshotUnit {
    #[must_use]
    pub const fn new(config: PlannerSnapshotConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
