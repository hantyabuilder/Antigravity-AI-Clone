//! Module agent_orchestrator::coder::coder_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CoderValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CoderValidatorUnit {
    config: CoderValidatorConfig,
    active: bool,
}

impl CoderValidatorUnit {
    #[must_use]
    pub const fn new(config: CoderValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
