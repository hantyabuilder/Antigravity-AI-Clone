//! Module gpui_shell::mermaid::mermaid_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MermaidRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MermaidRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MermaidRegistryUnit {
    config: MermaidRegistryConfig,
    active: bool,
}

impl MermaidRegistryUnit {
    #[must_use]
    pub const fn new(config: MermaidRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
