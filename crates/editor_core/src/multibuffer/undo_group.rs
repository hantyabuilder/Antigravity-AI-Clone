//! Module editor_core::multibuffer::undo_group.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UndoGroupConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for UndoGroupConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct UndoGroupUnit {
    config: UndoGroupConfig,
    active: bool,
}

impl UndoGroupUnit {
    #[must_use]
    pub const fn new(config: UndoGroupConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
