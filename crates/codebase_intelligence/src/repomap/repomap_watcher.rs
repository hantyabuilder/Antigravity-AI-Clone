//! Module codebase_intelligence::repomap::repomap_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepomapWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepomapWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepomapWatcherUnit {
    config: RepomapWatcherConfig,
    active: bool,
}

impl RepomapWatcherUnit {
    #[must_use]
    pub const fn new(config: RepomapWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
