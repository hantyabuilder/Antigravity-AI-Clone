//! Module gpui_shell::taffy_layout::taffy_layout_adapter.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutAdapterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutAdapterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutAdapterUnit {
    config: TaffyLayoutAdapterConfig,
    active: bool,
}

impl TaffyLayoutAdapterUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutAdapterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
