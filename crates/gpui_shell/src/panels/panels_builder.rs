//! Module gpui_shell::panels::panels_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsBuilderUnit {
    config: PanelsBuilderConfig,
    active: bool,
}

impl PanelsBuilderUnit {
    #[must_use]
    pub const fn new(config: PanelsBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
