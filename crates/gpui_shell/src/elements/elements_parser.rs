//! Module gpui_shell::elements::elements_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsParserUnit {
    config: ElementsParserConfig,
    active: bool,
}

impl ElementsParserUnit {
    #[must_use]
    pub const fn new(config: ElementsParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
