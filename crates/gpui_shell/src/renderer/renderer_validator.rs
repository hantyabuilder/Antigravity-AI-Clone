//! Module gpui_shell::renderer::renderer_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererValidatorUnit {
    config: RendererValidatorConfig,
    active: bool,
}

impl RendererValidatorUnit {
    #[must_use]
    pub const fn new(config: RendererValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
