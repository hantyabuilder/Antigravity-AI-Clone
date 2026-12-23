//! Module gpui_shell::artifact_viewer::artifact_viewer_policy.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerPolicyConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerPolicyConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerPolicyUnit {
    config: ArtifactViewerPolicyConfig,
    active: bool,
}

impl ArtifactViewerPolicyUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerPolicyConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
