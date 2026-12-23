//! Module gpui_shell::theme::theme_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ThemeExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ThemeExecutorUnit {
    config: ThemeExecutorConfig,
    active: bool,
}

impl ThemeExecutorUnit {
    #[must_use]
    pub const fn new(config: ThemeExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
