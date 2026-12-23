//! Module gpui_shell::mermaid::mermaid_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MermaidStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MermaidStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MermaidStoreUnit {
    config: MermaidStoreConfig,
    active: bool,
}

impl MermaidStoreUnit {
    #[must_use]
    pub const fn new(config: MermaidStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
