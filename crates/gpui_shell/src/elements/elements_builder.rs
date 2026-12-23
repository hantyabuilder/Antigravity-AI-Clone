//! Module gpui_shell::elements::elements_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsBuilderUnit {
    config: ElementsBuilderConfig,
    active: bool,
}

impl ElementsBuilderUnit {
    #[must_use]
    pub const fn new(config: ElementsBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
