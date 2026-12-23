//! Module gpui_shell::input::input_snapshot.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InputSnapshotConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InputSnapshotConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InputSnapshotUnit {
    config: InputSnapshotConfig,
    active: bool,
}

impl InputSnapshotUnit {
    #[must_use]
    pub const fn new(config: InputSnapshotConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
