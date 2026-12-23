//! Module agent_orchestrator::dag::dag_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DagRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DagRouterUnit {
    config: DagRouterConfig,
    active: bool,
}

impl DagRouterUnit {
    #[must_use]
    pub const fn new(config: DagRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
