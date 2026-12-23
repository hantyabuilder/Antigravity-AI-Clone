//! Module agent_orchestrator::scheduler::scheduler_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchedulerRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchedulerRegistryUnit {
    config: SchedulerRegistryConfig,
    active: bool,
}

impl SchedulerRegistryUnit {
    #[must_use]
    pub const fn new(config: SchedulerRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
