//! Module gpui_shell::elements::elements_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ElementsWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ElementsWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ElementsWatcherUnit {
    config: ElementsWatcherConfig,
    active: bool,
}

impl ElementsWatcherUnit {
    #[must_use]
    pub const fn new(config: ElementsWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
