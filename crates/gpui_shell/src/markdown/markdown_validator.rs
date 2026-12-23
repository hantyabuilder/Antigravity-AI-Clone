//! Module gpui_shell::markdown::markdown_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MarkdownValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MarkdownValidatorUnit {
    config: MarkdownValidatorConfig,
    active: bool,
}

impl MarkdownValidatorUnit {
    #[must_use]
    pub const fn new(config: MarkdownValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
