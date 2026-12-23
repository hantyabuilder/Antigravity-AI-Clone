//! Module gpui_shell::taffy_layout::taffy_layout_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutBuilderUnit {
    config: TaffyLayoutBuilderConfig,
    active: bool,
}

impl TaffyLayoutBuilderUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
