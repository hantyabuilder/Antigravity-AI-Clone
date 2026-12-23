//! Module agent_orchestrator::reviewer::reviewer_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ReviewerRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ReviewerRouterUnit {
    config: ReviewerRouterConfig,
    active: bool,
}

impl ReviewerRouterUnit {
    #[must_use]
    pub const fn new(config: ReviewerRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
