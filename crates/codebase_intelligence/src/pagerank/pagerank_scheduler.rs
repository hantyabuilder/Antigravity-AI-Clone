//! Module codebase_intelligence::pagerank::pagerank_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagerankSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PagerankSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PagerankSchedulerUnit {
    config: PagerankSchedulerConfig,
    active: bool,
}

impl PagerankSchedulerUnit {
    #[must_use]
    pub const fn new(config: PagerankSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
