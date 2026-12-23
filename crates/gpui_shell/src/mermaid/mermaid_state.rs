//! Module gpui_shell::mermaid::mermaid_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MermaidStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MermaidStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MermaidStateUnit {
    config: MermaidStateConfig,
    active: bool,
}

impl MermaidStateUnit {
    #[must_use]
    pub const fn new(config: MermaidStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
