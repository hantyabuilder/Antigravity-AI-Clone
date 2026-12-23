//! Module gpui_shell::markdown::markdown_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MarkdownPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MarkdownPlannerUnit {
    config: MarkdownPlannerConfig,
    active: bool,
}

impl MarkdownPlannerUnit {
    #[must_use]
    pub const fn new(config: MarkdownPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
