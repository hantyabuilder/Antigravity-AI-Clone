//! Module gpui_shell::elements::elements_config.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsConfigConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsConfigConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsConfigUnit {
    config: ElementsConfigConfig,
    active: bool,
}

impl ElementsConfigUnit {
    #[must_use]
    pub const fn new(config: ElementsConfigConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
