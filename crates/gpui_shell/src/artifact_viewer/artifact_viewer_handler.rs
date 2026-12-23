//! Module gpui_shell::artifact_viewer::artifact_viewer_handler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerHandlerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerHandlerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerHandlerUnit {
    config: ArtifactViewerHandlerConfig,
    active: bool,
}

impl ArtifactViewerHandlerUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerHandlerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
