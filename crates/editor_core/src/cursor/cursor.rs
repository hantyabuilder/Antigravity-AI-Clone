//! Module editor_core::cursor::cursor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CursorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CursorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CursorUnit {
    config: CursorConfig,
    active: bool,
}

impl CursorUnit {
    #[must_use]
    pub const fn new(config: CursorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
