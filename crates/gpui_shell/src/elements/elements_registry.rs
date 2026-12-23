//! Module gpui_shell::elements::elements_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsRegistryUnit {
    config: ElementsRegistryConfig,
    active: bool,
}

impl ElementsRegistryUnit {
    #[must_use]
    pub const fn new(config: ElementsRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
