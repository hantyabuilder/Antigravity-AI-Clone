//! Module gpui_shell::mermaid::mermaid_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MermaidParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MermaidParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MermaidParserUnit {
    config: MermaidParserConfig,
    active: bool,
}

impl MermaidParserUnit {
    #[must_use]
    pub const fn new(config: MermaidParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
