//! Module gpui_shell::panels::panels_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsParserUnit {
    config: PanelsParserConfig,
    active: bool,
}

impl PanelsParserUnit {
    #[must_use]
    pub const fn new(config: PanelsParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
