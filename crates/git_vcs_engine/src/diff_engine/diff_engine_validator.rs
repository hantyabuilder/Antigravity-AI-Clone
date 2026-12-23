//! Module git_vcs_engine::diff_engine::diff_engine_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffEngineValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiffEngineValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiffEngineValidatorUnit {
    config: DiffEngineValidatorConfig,
    active: bool,
}

impl DiffEngineValidatorUnit {
    #[must_use]
    pub const fn new(config: DiffEngineValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
