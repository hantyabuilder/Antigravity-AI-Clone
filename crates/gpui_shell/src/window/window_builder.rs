//! Module gpui_shell::window::window_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WindowBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WindowBuilderUnit {
    config: WindowBuilderConfig,
    active: bool,
}

impl WindowBuilderUnit {
    #[must_use]
    pub const fn new(config: WindowBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
