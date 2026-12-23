//! Module terminal_pty::rendering::rendering_types.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderingTypesConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RenderingTypesConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RenderingTypesUnit {
    config: RenderingTypesConfig,
    active: bool,
}

impl RenderingTypesUnit {
    #[must_use]
    pub const fn new(config: RenderingTypesConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
