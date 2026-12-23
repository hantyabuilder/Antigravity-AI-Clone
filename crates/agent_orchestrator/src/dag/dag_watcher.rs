//! Module agent_orchestrator::dag::dag_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DagWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DagWatcherUnit {
    config: DagWatcherConfig,
    active: bool,
}

impl DagWatcherUnit {
    #[must_use]
    pub const fn new(config: DagWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
