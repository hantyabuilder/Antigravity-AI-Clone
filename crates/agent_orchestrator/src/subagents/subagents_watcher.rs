//! Module agent_orchestrator::subagents::subagents_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentsWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SubagentsWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SubagentsWatcherUnit {
    config: SubagentsWatcherConfig,
    active: bool,
}

impl SubagentsWatcherUnit {
    #[must_use]
    pub const fn new(config: SubagentsWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
