//! Module agent_orchestrator::dag::dag_indexer.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagIndexerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DagIndexerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DagIndexerUnit {
    config: DagIndexerConfig,
    active: bool,
}

impl DagIndexerUnit {
    #[must_use]
    pub const fn new(config: DagIndexerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
