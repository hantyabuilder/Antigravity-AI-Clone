//! Module gpui_shell::shaders::shaders_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadersParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShadersParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShadersParserUnit {
    config: ShadersParserConfig,
    active: bool,
}

impl ShadersParserUnit {
    #[must_use]
    pub const fn new(config: ShadersParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
