//! Module agent_orchestrator::scheduler::scheduler_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchedulerBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchedulerBuilderUnit {
    config: SchedulerBuilderConfig,
    active: bool,
}

impl SchedulerBuilderUnit {
    #[must_use]
    pub const fn new(config: SchedulerBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
