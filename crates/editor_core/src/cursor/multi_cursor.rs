//! Module editor_core::cursor::multi_cursor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultiCursorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MultiCursorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MultiCursorUnit {
    config: MultiCursorConfig,
    active: bool,
}

impl MultiCursorUnit {
    #[must_use]
    pub const fn new(config: MultiCursorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
