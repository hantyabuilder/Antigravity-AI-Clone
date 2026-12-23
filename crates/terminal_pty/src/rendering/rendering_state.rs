//! Module terminal_pty::rendering::rendering_state.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RenderingStateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RenderingStateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RenderingStateUnit {
    config: RenderingStateConfig,
    active: bool,
}

impl RenderingStateUnit {
    #[must_use]
    pub const fn new(config: RenderingStateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
