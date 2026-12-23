//! Module gpui_shell::theme::theme_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThemeRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeRegistryUnit {
    config: ThemeRegistryConfig,
    active: bool,
}

impl ThemeRegistryUnit {
    #[must_use]
    pub const fn new(config: ThemeRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
