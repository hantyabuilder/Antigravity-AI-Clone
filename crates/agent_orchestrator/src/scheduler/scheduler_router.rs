//! Module agent_orchestrator::scheduler::scheduler_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchedulerRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SchedulerRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SchedulerRouterUnit {
    config: SchedulerRouterConfig,
    active: bool,
}

impl SchedulerRouterUnit {
    #[must_use]
    pub const fn new(config: SchedulerRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
