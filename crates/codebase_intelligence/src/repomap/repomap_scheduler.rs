//! Module codebase_intelligence::repomap::repomap_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepomapSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepomapSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepomapSchedulerUnit {
    config: RepomapSchedulerConfig,
    active: bool,
}

impl RepomapSchedulerUnit {
    #[must_use]
    pub const fn new(config: RepomapSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
