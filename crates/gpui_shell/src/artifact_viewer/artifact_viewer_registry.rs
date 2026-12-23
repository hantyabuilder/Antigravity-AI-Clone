//! Module gpui_shell::artifact_viewer::artifact_viewer_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerRegistryUnit {
    config: ArtifactViewerRegistryConfig,
    active: bool,
}

impl ArtifactViewerRegistryUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
