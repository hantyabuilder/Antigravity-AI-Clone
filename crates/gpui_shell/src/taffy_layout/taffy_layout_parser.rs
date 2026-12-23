//! Module gpui_shell::taffy_layout::taffy_layout_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutParserUnit {
    config: TaffyLayoutParserConfig,
    active: bool,
}

impl TaffyLayoutParserUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
