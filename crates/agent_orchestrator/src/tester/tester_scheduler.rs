//! Module agent_orchestrator::tester::tester_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TesterSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TesterSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TesterSchedulerUnit {
    config: TesterSchedulerConfig,
    active: bool,
}

impl TesterSchedulerUnit {
    #[must_use]
    pub const fn new(config: TesterSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
