//! Module gpui_shell::mermaid::mermaid_types.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MermaidTypesConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MermaidTypesConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MermaidTypesUnit {
    config: MermaidTypesConfig,
    active: bool,
}

impl MermaidTypesUnit {
    #[must_use]
    pub const fn new(config: MermaidTypesConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
