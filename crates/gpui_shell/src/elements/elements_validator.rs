//! Module gpui_shell::elements::elements_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsValidatorUnit {
    config: ElementsValidatorConfig,
    active: bool,
}

impl ElementsValidatorUnit {
    #[must_use]
    pub const fn new(config: ElementsValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
