//! Module gpui_shell::artifact_viewer::artifact_viewer_snapshot.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerSnapshotConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerSnapshotConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerSnapshotUnit {
    config: ArtifactViewerSnapshotConfig,
    active: bool,
}

impl ArtifactViewerSnapshotUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerSnapshotConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
