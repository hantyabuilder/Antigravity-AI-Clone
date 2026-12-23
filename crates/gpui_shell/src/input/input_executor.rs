//! Module gpui_shell::input::input_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputExecutorUnit {
    config: InputExecutorConfig,
    active: bool,
}

impl InputExecutorUnit {
    #[must_use]
    pub const fn new(config: InputExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
