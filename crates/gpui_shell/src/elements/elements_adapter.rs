//! Module gpui_shell::elements::elements_adapter.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsAdapterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsAdapterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsAdapterUnit {
    config: ElementsAdapterConfig,
    active: bool,
}

impl ElementsAdapterUnit {
    #[must_use]
    pub const fn new(config: ElementsAdapterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
