//! Module gpui_shell::mermaid::mermaid_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MermaidConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MermaidConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MermaidConfigUnit {
    config: MermaidConfigConfig,
    active: bool,
}

impl MermaidConfigUnit {
    #[must_use]
    pub const fn new(config: MermaidConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
