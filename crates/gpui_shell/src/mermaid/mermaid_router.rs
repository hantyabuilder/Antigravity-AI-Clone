//! Module gpui_shell::mermaid::mermaid_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MermaidRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MermaidRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MermaidRouterUnit {
    config: MermaidRouterConfig,
    active: bool,
}

impl MermaidRouterUnit {
    #[must_use]
    pub const fn new(config: MermaidRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
