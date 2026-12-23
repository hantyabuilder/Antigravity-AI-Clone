//! Module agent_orchestrator::subagents::subagents_snapshot.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsSnapshotConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsSnapshotConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsSnapshotUnit {
    config: SubagentsSnapshotConfig,
    active: bool,
}

impl SubagentsSnapshotUnit {
    #[must_use]
    pub const fn new(config: SubagentsSnapshotConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
