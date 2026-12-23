//! Module gpui_shell::focus::focus_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FocusRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FocusRegistryUnit {
    config: FocusRegistryConfig,
    active: bool,
}

impl FocusRegistryUnit {
    #[must_use]
    pub const fn new(config: FocusRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
