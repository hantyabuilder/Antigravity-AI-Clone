//! Module gpui_shell::taffy_layout::taffy_layout_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutValidatorUnit {
    config: TaffyLayoutValidatorConfig,
    active: bool,
}

impl TaffyLayoutValidatorUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
