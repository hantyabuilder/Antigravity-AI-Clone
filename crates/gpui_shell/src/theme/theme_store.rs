//! Module gpui_shell::theme::theme_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThemeStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeStoreUnit {
    config: ThemeStoreConfig,
    active: bool,
}

impl ThemeStoreUnit {
    #[must_use]
    pub const fn new(config: ThemeStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
