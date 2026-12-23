//! Module gpui_shell::markdown::markdown_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MarkdownCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MarkdownCodecUnit {
    config: MarkdownCodecConfig,
    active: bool,
}

impl MarkdownCodecUnit {
    #[must_use]
    pub const fn new(config: MarkdownCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
