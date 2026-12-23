//! Module codebase_intelligence::cache::cache_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CacheSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CacheSchedulerUnit {
    config: CacheSchedulerConfig,
    active: bool,
}

impl CacheSchedulerUnit {
    #[must_use]
    pub const fn new(config: CacheSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
