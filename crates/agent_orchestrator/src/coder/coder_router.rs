//! Module agent_orchestrator::coder::coder_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CoderRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CoderRouterUnit {
    config: CoderRouterConfig,
    active: bool,
}

impl CoderRouterUnit {
    #[must_use]
    pub const fn new(config: CoderRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
