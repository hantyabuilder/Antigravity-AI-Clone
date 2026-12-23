//! Module editor_core::cursor::merge_cursors.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeCursorsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MergeCursorsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MergeCursorsUnit {
    config: MergeCursorsConfig,
    active: bool,
}

impl MergeCursorsUnit {
    #[must_use]
    pub const fn new(config: MergeCursorsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
