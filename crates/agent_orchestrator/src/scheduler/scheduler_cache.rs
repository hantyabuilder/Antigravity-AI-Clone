//! Module agent_orchestrator::scheduler::scheduler_cache.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerCacheConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchedulerCacheConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchedulerCacheUnit {
    config: SchedulerCacheConfig,
    active: bool,
}

impl SchedulerCacheUnit {
    #[must_use]
    pub const fn new(config: SchedulerCacheConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
