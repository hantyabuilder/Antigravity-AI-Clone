//! Module gpui_shell::theme::theme_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThemeDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeDispatcherUnit {
    config: ThemeDispatcherConfig,
    active: bool,
}

impl ThemeDispatcherUnit {
    #[must_use]
    pub const fn new(config: ThemeDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
