//! Module gpui_shell::panels::panels_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsConfigUnit {
    config: PanelsConfigConfig,
    active: bool,
}

impl PanelsConfigUnit {
    #[must_use]
    pub const fn new(config: PanelsConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
