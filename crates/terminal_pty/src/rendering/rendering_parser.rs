//! Module terminal_pty::rendering::rendering_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderingParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RenderingParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RenderingParserUnit {
    config: RenderingParserConfig,
    active: bool,
}

impl RenderingParserUnit {
    #[must_use]
    pub const fn new(config: RenderingParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
