//! Module gpui_shell::artifact_viewer::artifact_viewer_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerStoreUnit {
    config: ArtifactViewerStoreConfig,
    active: bool,
}

impl ArtifactViewerStoreUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
