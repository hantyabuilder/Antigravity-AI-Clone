//! Module gpui_shell::focus::focus_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FocusDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FocusDispatcherUnit {
    config: FocusDispatcherConfig,
    active: bool,
}

impl FocusDispatcherUnit {
    #[must_use]
    pub const fn new(config: FocusDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
