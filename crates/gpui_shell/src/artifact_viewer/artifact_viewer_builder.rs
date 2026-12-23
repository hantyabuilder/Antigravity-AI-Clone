//! Module gpui_shell::artifact_viewer::artifact_viewer_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerBuilderUnit {
    config: ArtifactViewerBuilderConfig,
    active: bool,
}

impl ArtifactViewerBuilderUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
