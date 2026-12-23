//! Module codebase_intelligence::bm25::bm25_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bm25WatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Bm25WatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Bm25WatcherUnit {
    config: Bm25WatcherConfig,
    active: bool,
}

impl Bm25WatcherUnit {
    #[must_use]
    pub const fn new(config: Bm25WatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
