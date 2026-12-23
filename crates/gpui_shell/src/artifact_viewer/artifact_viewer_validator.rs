//! Module gpui_shell::artifact_viewer::artifact_viewer_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerValidatorUnit {
    config: ArtifactViewerValidatorConfig,
    active: bool,
}

impl ArtifactViewerValidatorUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
