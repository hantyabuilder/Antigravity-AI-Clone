//! Module gpui_shell::window::window_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WindowExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WindowExecutorUnit {
    config: WindowExecutorConfig,
    active: bool,
}

impl WindowExecutorUnit {
    #[must_use]
    pub const fn new(config: WindowExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
