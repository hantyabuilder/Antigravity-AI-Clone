//! Module gpui_shell::artifact_viewer::artifact_viewer_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerWatcherUnit {
    config: ArtifactViewerWatcherConfig,
    active: bool,
}

impl ArtifactViewerWatcherUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
