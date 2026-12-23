//! Module gpui_shell::renderer::renderer_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererParserUnit {
    config: RendererParserConfig,
    active: bool,
}

impl RendererParserUnit {
    #[must_use]
    pub const fn new(config: RendererParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
