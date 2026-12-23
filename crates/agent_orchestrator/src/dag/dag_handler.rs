//! Module agent_orchestrator::dag::dag_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DagHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DagHandlerUnit {
    config: DagHandlerConfig,
    active: bool,
}

impl DagHandlerUnit {
    #[must_use]
    pub const fn new(config: DagHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
