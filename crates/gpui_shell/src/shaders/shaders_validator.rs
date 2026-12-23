//! Module gpui_shell::shaders::shaders_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadersValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShadersValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShadersValidatorUnit {
    config: ShadersValidatorConfig,
    active: bool,
}

impl ShadersValidatorUnit {
    #[must_use]
    pub const fn new(config: ShadersValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
