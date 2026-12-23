//! Module gpui_shell::mermaid::mermaid_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MermaidCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MermaidCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MermaidCodecUnit {
    config: MermaidCodecConfig,
    active: bool,
}

impl MermaidCodecUnit {
    #[must_use]
    pub const fn new(config: MermaidCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
