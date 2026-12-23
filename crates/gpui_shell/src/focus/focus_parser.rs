//! Module gpui_shell::focus::focus_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FocusParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FocusParserUnit {
    config: FocusParserConfig,
    active: bool,
}

impl FocusParserUnit {
    #[must_use]
    pub const fn new(config: FocusParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
