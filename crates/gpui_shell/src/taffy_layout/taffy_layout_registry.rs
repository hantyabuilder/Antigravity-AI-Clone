//! Module gpui_shell::taffy_layout::taffy_layout_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutRegistryUnit {
    config: TaffyLayoutRegistryConfig,
    active: bool,
}

impl TaffyLayoutRegistryUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
