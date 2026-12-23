//! Module agent_orchestrator::self_correction::self_correction_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfCorrectionValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SelfCorrectionValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SelfCorrectionValidatorUnit {
    config: SelfCorrectionValidatorConfig,
    active: bool,
}

impl SelfCorrectionValidatorUnit {
    #[must_use]
    pub const fn new(config: SelfCorrectionValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
