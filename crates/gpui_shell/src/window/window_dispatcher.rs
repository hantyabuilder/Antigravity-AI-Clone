//! Module gpui_shell::window::window_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WindowDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WindowDispatcherUnit {
    config: WindowDispatcherConfig,
    active: bool,
}

impl WindowDispatcherUnit {
    #[must_use]
    pub const fn new(config: WindowDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
