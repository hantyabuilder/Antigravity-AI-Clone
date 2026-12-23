//! Module editor_core::cursor::sort_cursors.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SortCursorsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SortCursorsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SortCursorsUnit {
    config: SortCursorsConfig,
    active: bool,
}

impl SortCursorsUnit {
    #[must_use]
    pub const fn new(config: SortCursorsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
