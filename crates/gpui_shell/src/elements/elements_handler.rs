//! Module gpui_shell::elements::elements_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsHandlerUnit {
    config: ElementsHandlerConfig,
    active: bool,
}

impl ElementsHandlerUnit {
    #[must_use]
    pub const fn new(config: ElementsHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
