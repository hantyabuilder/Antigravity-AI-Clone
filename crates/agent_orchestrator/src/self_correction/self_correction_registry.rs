//! Module agent_orchestrator::self_correction::self_correction_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfCorrectionRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelfCorrectionRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelfCorrectionRegistryUnit {
    config: SelfCorrectionRegistryConfig,
    active: bool,
}

impl SelfCorrectionRegistryUnit {
    #[must_use]
    pub const fn new(config: SelfCorrectionRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
