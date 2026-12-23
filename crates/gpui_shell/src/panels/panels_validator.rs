//! Module gpui_shell::panels::panels_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsValidatorUnit {
    config: PanelsValidatorConfig,
    active: bool,
}

impl PanelsValidatorUnit {
    #[must_use]
    pub const fn new(config: PanelsValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
