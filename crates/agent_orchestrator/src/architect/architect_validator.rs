//! Module agent_orchestrator::architect::architect_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchitectValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArchitectValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArchitectValidatorUnit {
    config: ArchitectValidatorConfig,
    active: bool,
}

impl ArchitectValidatorUnit {
    #[must_use]
    pub const fn new(config: ArchitectValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
