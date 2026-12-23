//! Module gpui_shell::taffy_layout::taffy_layout_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutRouterUnit {
    config: TaffyLayoutRouterConfig,
    active: bool,
}

impl TaffyLayoutRouterUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
