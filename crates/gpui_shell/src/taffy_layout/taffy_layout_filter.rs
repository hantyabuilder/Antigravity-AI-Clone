//! Module gpui_shell::taffy_layout::taffy_layout_filter.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutFilterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutFilterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutFilterUnit {
    config: TaffyLayoutFilterConfig,
    active: bool,
}

impl TaffyLayoutFilterUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutFilterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
