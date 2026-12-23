//! Module gpui_shell::focus::focus_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FocusStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FocusStoreUnit {
    config: FocusStoreConfig,
    active: bool,
}

impl FocusStoreUnit {
    #[must_use]
    pub const fn new(config: FocusStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
