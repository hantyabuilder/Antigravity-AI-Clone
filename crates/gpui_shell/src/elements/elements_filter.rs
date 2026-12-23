//! Module gpui_shell::elements::elements_filter.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsFilterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsFilterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsFilterUnit {
    config: ElementsFilterConfig,
    active: bool,
}

impl ElementsFilterUnit {
    #[must_use]
    pub const fn new(config: ElementsFilterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
