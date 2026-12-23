//! Module gpui_shell::artifact_viewer::artifact_viewer_metrics.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerMetricsConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerMetricsConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerMetricsUnit {
    config: ArtifactViewerMetricsConfig,
    active: bool,
}

impl ArtifactViewerMetricsUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerMetricsConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
