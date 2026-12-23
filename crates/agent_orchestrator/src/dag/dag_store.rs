//! Module agent_orchestrator::dag::dag_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DagStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DagStoreUnit {
    config: DagStoreConfig,
    active: bool,
}

impl DagStoreUnit {
    #[must_use]
    pub const fn new(config: DagStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
