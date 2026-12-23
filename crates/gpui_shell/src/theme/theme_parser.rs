//! Module gpui_shell::theme::theme_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThemeParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeParserUnit {
    config: ThemeParserConfig,
    active: bool,
}

impl ThemeParserUnit {
    #[must_use]
    pub const fn new(config: ThemeParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
