//! Module terminal_pty::rendering::rendering_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderingValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RenderingValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RenderingValidatorUnit {
    config: RenderingValidatorConfig,
    active: bool,
}

impl RenderingValidatorUnit {
    #[must_use]
    pub const fn new(config: RenderingValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
