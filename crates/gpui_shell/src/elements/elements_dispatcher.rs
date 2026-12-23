//! Module gpui_shell::elements::elements_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsDispatcherUnit {
    config: ElementsDispatcherConfig,
    active: bool,
}

impl ElementsDispatcherUnit {
    #[must_use]
    pub const fn new(config: ElementsDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
