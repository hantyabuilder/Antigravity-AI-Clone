//! Module gpui_shell::artifact_viewer::artifact_viewer_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerSchedulerUnit {
    config: ArtifactViewerSchedulerConfig,
    active: bool,
}

impl ArtifactViewerSchedulerUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
