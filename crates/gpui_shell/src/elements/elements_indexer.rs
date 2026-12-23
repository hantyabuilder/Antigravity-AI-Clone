//! Module gpui_shell::elements::elements_indexer.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsIndexerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsIndexerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsIndexerUnit {
    config: ElementsIndexerConfig,
    active: bool,
}

impl ElementsIndexerUnit {
    #[must_use]
    pub const fn new(config: ElementsIndexerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
