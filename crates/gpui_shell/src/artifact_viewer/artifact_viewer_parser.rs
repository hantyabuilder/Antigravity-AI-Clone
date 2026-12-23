//! Module gpui_shell::artifact_viewer::artifact_viewer_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactViewerParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ArtifactViewerParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ArtifactViewerParserUnit {
    config: ArtifactViewerParserConfig,
    active: bool,
}

impl ArtifactViewerParserUnit {
    #[must_use]
    pub const fn new(config: ArtifactViewerParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
