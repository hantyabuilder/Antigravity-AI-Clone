//! Module gpui_shell::renderer::renderer_snapshot.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RendererSnapshotConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RendererSnapshotConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RendererSnapshotUnit {
    config: RendererSnapshotConfig,
    active: bool,
}

impl RendererSnapshotUnit {
    #[must_use]
    pub const fn new(config: RendererSnapshotConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
