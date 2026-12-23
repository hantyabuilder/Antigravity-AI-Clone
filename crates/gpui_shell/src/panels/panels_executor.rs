//! Module gpui_shell::panels::panels_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PanelsExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PanelsExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PanelsExecutorUnit {
    config: PanelsExecutorConfig,
    active: bool,
}

impl PanelsExecutorUnit {
    #[must_use]
    pub const fn new(config: PanelsExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
