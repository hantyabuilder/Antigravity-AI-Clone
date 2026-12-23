//! Module terminal_pty::rendering::rendering_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderingBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RenderingBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RenderingBuilderUnit {
    config: RenderingBuilderConfig,
    active: bool,
}

impl RenderingBuilderUnit {
    #[must_use]
    pub const fn new(config: RenderingBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
