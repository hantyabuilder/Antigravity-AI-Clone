//! Module gpui_shell::artifact_viewer::artifact_viewer_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerExecutorUnit {
    config: ArtifactViewerExecutorConfig,
    active: bool,
}

impl ArtifactViewerExecutorUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
