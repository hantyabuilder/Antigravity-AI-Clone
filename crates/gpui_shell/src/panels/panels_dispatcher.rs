//! Module gpui_shell::panels::panels_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsDispatcherUnit {
    config: PanelsDispatcherConfig,
    active: bool,
}

impl PanelsDispatcherUnit {
    #[must_use]
    pub const fn new(config: PanelsDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
