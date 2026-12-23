//! Module gpui_shell::artifact_viewer::artifact_viewer_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerRouterUnit {
    config: ArtifactViewerRouterConfig,
    active: bool,
}

impl ArtifactViewerRouterUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
