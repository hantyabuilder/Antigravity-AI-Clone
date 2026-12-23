//! Module gpui_shell::renderer::renderer_indexer.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererIndexerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererIndexerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererIndexerUnit {
    config: RendererIndexerConfig,
    active: bool,
}

impl RendererIndexerUnit {
    #[must_use]
    pub const fn new(config: RendererIndexerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
