//! Module gpui_shell::input::input_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputParserUnit {
    config: InputParserConfig,
    active: bool,
}

impl InputParserUnit {
    #[must_use]
    pub const fn new(config: InputParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
