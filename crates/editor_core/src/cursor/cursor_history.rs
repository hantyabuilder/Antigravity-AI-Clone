//! Module editor_core::cursor::cursor_history.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CursorHistoryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CursorHistoryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CursorHistoryUnit {
    config: CursorHistoryConfig,
    active: bool,
}

impl CursorHistoryUnit {
    #[must_use]
    pub const fn new(config: CursorHistoryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
