//! Module agent_orchestrator::coder::coder_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CoderRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CoderRegistryUnit {
    config: CoderRegistryConfig,
    active: bool,
}

impl CoderRegistryUnit {
    #[must_use]
    pub const fn new(config: CoderRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
