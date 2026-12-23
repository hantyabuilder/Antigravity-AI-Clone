//! Module gpui_shell::mermaid::mermaid_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MermaidValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MermaidValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MermaidValidatorUnit {
    config: MermaidValidatorConfig,
    active: bool,
}

impl MermaidValidatorUnit {
    #[must_use]
    pub const fn new(config: MermaidValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
