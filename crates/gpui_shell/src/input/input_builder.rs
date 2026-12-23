//! Module gpui_shell::input::input_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputBuilderUnit {
    config: InputBuilderConfig,
    active: bool,
}

impl InputBuilderUnit {
    #[must_use]
    pub const fn new(config: InputBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
