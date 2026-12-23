//! Module gpui_shell::elements::elements_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsStoreUnit {
    config: ElementsStoreConfig,
    active: bool,
}

impl ElementsStoreUnit {
    #[must_use]
    pub const fn new(config: ElementsStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
