//! Module gpui_shell::artifact_viewer::artifact_viewer_indexer.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerIndexerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerIndexerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerIndexerUnit {
    config: ArtifactViewerIndexerConfig,
    active: bool,
}

impl ArtifactViewerIndexerUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerIndexerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
