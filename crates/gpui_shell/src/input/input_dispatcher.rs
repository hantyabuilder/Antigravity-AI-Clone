//! Module gpui_shell::input::input_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputDispatcherUnit {
    config: InputDispatcherConfig,
    active: bool,
}

impl InputDispatcherUnit {
    #[must_use]
    pub const fn new(config: InputDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
