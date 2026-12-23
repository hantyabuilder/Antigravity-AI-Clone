//! Module gpui_shell::taffy_layout::taffy_layout_snapshot.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaffyLayoutSnapshotConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TaffyLayoutSnapshotConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TaffyLayoutSnapshotUnit {
    config: TaffyLayoutSnapshotConfig,
    active: bool,
}

impl TaffyLayoutSnapshotUnit {
    #[must_use]
    pub const fn new(config: TaffyLayoutSnapshotConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
