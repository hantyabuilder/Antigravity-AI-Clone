//! Module agent_orchestrator::architect::architect_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArchitectRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArchitectRouterUnit {
    config: ArchitectRouterConfig,
    active: bool,
}

impl ArchitectRouterUnit {
    #[must_use]
    pub const fn new(config: ArchitectRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
