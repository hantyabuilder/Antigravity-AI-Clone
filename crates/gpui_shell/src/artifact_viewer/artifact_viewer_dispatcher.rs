//! Module gpui_shell::artifact_viewer::artifact_viewer_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerDispatcherUnit {
    config: ArtifactViewerDispatcherConfig,
    active: bool,
}

impl ArtifactViewerDispatcherUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
