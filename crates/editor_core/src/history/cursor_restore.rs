//! Module editor_core::history::cursor_restore.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CursorRestoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CursorRestoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CursorRestoreUnit {
    config: CursorRestoreConfig,
    active: bool,
}

impl CursorRestoreUnit {
    #[must_use]
    pub const fn new(config: CursorRestoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
