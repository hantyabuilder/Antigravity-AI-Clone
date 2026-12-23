//! Module gpui_shell::theme::theme_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThemeHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeHandlerUnit {
    config: ThemeHandlerConfig,
    active: bool,
}

impl ThemeHandlerUnit {
    #[must_use]
    pub const fn new(config: ThemeHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
