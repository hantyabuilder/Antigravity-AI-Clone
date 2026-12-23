//! Module agent_orchestrator::dag::dag_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DagSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DagSchedulerUnit {
    config: DagSchedulerConfig,
    active: bool,
}

impl DagSchedulerUnit {
    #[must_use]
    pub const fn new(config: DagSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
