//! Module agent_orchestrator::dag::dag_snapshot.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagSnapshotConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DagSnapshotConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DagSnapshotUnit {
    config: DagSnapshotConfig,
    active: bool,
}

impl DagSnapshotUnit {
    #[must_use]
    pub const fn new(config: DagSnapshotConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
