//! Module gpui_shell::panels::panels_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsStoreUnit {
    config: PanelsStoreConfig,
    active: bool,
}

impl PanelsStoreUnit {
    #[must_use]
    pub const fn new(config: PanelsStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
