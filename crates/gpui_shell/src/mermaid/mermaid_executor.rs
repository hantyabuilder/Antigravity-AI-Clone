//! Module gpui_shell::mermaid::mermaid_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MermaidExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MermaidExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MermaidExecutorUnit {
    config: MermaidExecutorConfig,
    active: bool,
}

impl MermaidExecutorUnit {
    #[must_use]
    pub const fn new(config: MermaidExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
