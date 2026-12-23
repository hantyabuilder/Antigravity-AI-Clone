//! Module gpui_shell::panels::panels_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsRouterUnit {
    config: PanelsRouterConfig,
    active: bool,
}

impl PanelsRouterUnit {
    #[must_use]
    pub const fn new(config: PanelsRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
