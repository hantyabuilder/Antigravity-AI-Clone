//! Module editor_core::diff::line_diff.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineDiffConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for LineDiffConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct LineDiffUnit {
    config: LineDiffConfig,
    active: bool,
}

impl LineDiffUnit {
    #[must_use]
    pub const fn new(config: LineDiffConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
