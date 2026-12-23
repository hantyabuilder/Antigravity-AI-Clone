//! Module agent_orchestrator::self_correction::self_correction_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfCorrectionBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelfCorrectionBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelfCorrectionBuilderUnit {
    config: SelfCorrectionBuilderConfig,
    active: bool,
}

impl SelfCorrectionBuilderUnit {
    #[must_use]
    pub const fn new(config: SelfCorrectionBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
