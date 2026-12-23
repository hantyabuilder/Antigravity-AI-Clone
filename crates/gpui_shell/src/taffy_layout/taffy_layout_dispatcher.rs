//! Module gpui_shell::taffy_layout::taffy_layout_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutDispatcherUnit {
    config: TaffyLayoutDispatcherConfig,
    active: bool,
}

impl TaffyLayoutDispatcherUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
