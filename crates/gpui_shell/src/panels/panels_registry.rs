//! Module gpui_shell::panels::panels_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsRegistryUnit {
    config: PanelsRegistryConfig,
    active: bool,
}

impl PanelsRegistryUnit {
    #[must_use]
    pub const fn new(config: PanelsRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
