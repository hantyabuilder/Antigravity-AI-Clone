//! Module gpui_shell::artifact_viewer::artifact_viewer_planner.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerPlannerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerPlannerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerPlannerUnit {
    config: ArtifactViewerPlannerConfig,
    active: bool,
}

impl ArtifactViewerPlannerUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerPlannerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
