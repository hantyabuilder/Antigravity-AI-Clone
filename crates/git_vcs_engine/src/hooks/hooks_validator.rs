//! Module git_vcs_engine::hooks::hooks_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HooksValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HooksValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HooksValidatorUnit {
    config: HooksValidatorConfig,
    active: bool,
}

impl HooksValidatorUnit {
    #[must_use]
    pub const fn new(config: HooksValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
