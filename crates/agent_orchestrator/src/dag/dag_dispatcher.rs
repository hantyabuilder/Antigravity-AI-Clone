//! Module agent_orchestrator::dag::dag_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DagDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DagDispatcherUnit {
    config: DagDispatcherConfig,
    active: bool,
}

impl DagDispatcherUnit {
    #[must_use]
    pub const fn new(config: DagDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
