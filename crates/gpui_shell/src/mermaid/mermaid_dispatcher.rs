//! Module gpui_shell::mermaid::mermaid_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MermaidDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MermaidDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MermaidDispatcherUnit {
    config: MermaidDispatcherConfig,
    active: bool,
}

impl MermaidDispatcherUnit {
    #[must_use]
    pub const fn new(config: MermaidDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
