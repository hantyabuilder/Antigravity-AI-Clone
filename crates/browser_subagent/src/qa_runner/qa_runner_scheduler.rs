//! Module browser_subagent::qa_runner::qa_runner_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaRunnerSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QaRunnerSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QaRunnerSchedulerUnit {
    config: QaRunnerSchedulerConfig,
    active: bool,
}

impl QaRunnerSchedulerUnit {
    #[must_use]
    pub const fn new(config: QaRunnerSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
