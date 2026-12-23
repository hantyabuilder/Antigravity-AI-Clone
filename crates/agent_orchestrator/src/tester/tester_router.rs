//! Module agent_orchestrator::tester::tester_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TesterRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TesterRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TesterRouterUnit {
    config: TesterRouterConfig,
    active: bool,
}

impl TesterRouterUnit {
    #[must_use]
    pub const fn new(config: TesterRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
