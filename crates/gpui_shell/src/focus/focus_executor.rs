//! Module gpui_shell::focus::focus_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FocusExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FocusExecutorUnit {
    config: FocusExecutorConfig,
    active: bool,
}

impl FocusExecutorUnit {
    #[must_use]
    pub const fn new(config: FocusExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
