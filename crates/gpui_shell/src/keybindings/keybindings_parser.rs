//! Module gpui_shell::keybindings::keybindings_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindingsParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for KeybindingsParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct KeybindingsParserUnit {
    config: KeybindingsParserConfig,
    active: bool,
}

impl KeybindingsParserUnit {
    #[must_use]
    pub const fn new(config: KeybindingsParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
