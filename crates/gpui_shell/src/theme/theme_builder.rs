//! Module gpui_shell::theme::theme_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThemeBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeBuilderUnit {
    config: ThemeBuilderConfig,
    active: bool,
}

impl ThemeBuilderUnit {
    #[must_use]
    pub const fn new(config: ThemeBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
