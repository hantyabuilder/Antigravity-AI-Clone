//! Module gpui_shell::shaders::shaders_snapshot.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShadersSnapshotConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ShadersSnapshotConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ShadersSnapshotUnit {
    config: ShadersSnapshotConfig,
    active: bool,
}

impl ShadersSnapshotUnit {
    #[must_use]
    pub const fn new(config: ShadersSnapshotConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
