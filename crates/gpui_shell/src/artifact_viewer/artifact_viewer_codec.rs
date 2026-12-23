//! Module gpui_shell::artifact_viewer::artifact_viewer_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerCodecUnit {
    config: ArtifactViewerCodecConfig,
    active: bool,
}

impl ArtifactViewerCodecUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
