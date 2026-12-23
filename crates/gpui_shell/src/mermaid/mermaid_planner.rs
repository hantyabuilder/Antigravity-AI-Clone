//! Module gpui_shell::mermaid::mermaid_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MermaidPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MermaidPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MermaidPlannerUnit {
    config: MermaidPlannerConfig,
    active: bool,
}

impl MermaidPlannerUnit {
    #[must_use]
    pub const fn new(config: MermaidPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
