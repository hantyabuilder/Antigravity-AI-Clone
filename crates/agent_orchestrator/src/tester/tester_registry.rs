//! Module agent_orchestrator::tester::tester_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TesterRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TesterRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TesterRegistryUnit {
    config: TesterRegistryConfig,
    active: bool,
}

impl TesterRegistryUnit {
    #[must_use]
    pub const fn new(config: TesterRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
