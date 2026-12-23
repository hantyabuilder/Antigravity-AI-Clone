//! Module codebase_intelligence::bm25::bm25_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bm25SchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Bm25SchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Bm25SchedulerUnit {
    config: Bm25SchedulerConfig,
    active: bool,
}

impl Bm25SchedulerUnit {
    #[must_use]
    pub const fn new(config: Bm25SchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
