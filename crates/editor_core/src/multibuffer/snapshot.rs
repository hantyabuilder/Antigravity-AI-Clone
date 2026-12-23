//! Module editor_core::multibuffer::snapshot.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SnapshotConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SnapshotUnit {
    config: SnapshotConfig,
    active: bool,
}

impl SnapshotUnit {
    #[must_use]
    pub const fn new(config: SnapshotConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
