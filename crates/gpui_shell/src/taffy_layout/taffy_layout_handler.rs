//! Module gpui_shell::taffy_layout::taffy_layout_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutHandlerUnit {
    config: TaffyLayoutHandlerConfig,
    active: bool,
}

impl TaffyLayoutHandlerUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
