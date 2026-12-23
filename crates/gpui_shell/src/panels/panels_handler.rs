//! Module gpui_shell::panels::panels_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsHandlerUnit {
    config: PanelsHandlerConfig,
    active: bool,
}

impl PanelsHandlerUnit {
    #[must_use]
    pub const fn new(config: PanelsHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
