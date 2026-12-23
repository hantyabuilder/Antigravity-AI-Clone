//! Module gpui_shell::markdown::markdown_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MarkdownParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MarkdownParserUnit {
    config: MarkdownParserConfig,
    active: bool,
}

impl MarkdownParserUnit {
    #[must_use]
    pub const fn new(config: MarkdownParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
