//! Module agent_orchestrator::reviewer::reviewer_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReviewerSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReviewerSchedulerUnit {
    config: ReviewerSchedulerConfig,
    active: bool,
}

impl ReviewerSchedulerUnit {
    #[must_use]
    pub const fn new(config: ReviewerSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
