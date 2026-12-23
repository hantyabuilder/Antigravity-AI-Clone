//! Module gpui_shell::taffy_layout::taffy_layout_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutExecutorUnit {
    config: TaffyLayoutExecutorConfig,
    active: bool,
}

impl TaffyLayoutExecutorUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
