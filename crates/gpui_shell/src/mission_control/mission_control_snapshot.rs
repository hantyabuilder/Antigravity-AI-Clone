//! Module gpui_shell::mission_control::mission_control_snapshot.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlSnapshotConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for MissionControlSnapshotConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct MissionControlSnapshotUnit {
    config: MissionControlSnapshotConfig,
    active: bool,
}

impl MissionControlSnapshotUnit {
    #[must_use]
    pub const fn new(config: MissionControlSnapshotConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
