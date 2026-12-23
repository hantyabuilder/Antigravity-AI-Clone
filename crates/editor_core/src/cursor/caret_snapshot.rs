//! Module editor_core::cursor::caret_snapshot.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CaretSnapshotConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CaretSnapshotConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CaretSnapshotUnit {
    config: CaretSnapshotConfig,
    active: bool,
}

impl CaretSnapshotUnit {
    #[must_use]
    pub const fn new(config: CaretSnapshotConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
