//! Module agent_orchestrator::coder::coder_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CoderWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CoderWatcherUnit {
    config: CoderWatcherConfig,
    active: bool,
}

impl CoderWatcherUnit {
    #[must_use]
    pub const fn new(config: CoderWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
