//! Module agent_orchestrator::dag::dag_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DagExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DagExecutorUnit {
    config: DagExecutorConfig,
    active: bool,
}

impl DagExecutorUnit {
    #[must_use]
    pub const fn new(config: DagExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
