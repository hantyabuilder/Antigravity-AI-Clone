//! Module editor_core::diff::char_diff.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CharDiffConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CharDiffConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CharDiffUnit {
    config: CharDiffConfig,
    active: bool,
}

impl CharDiffUnit {
    #[must_use]
    pub const fn new(config: CharDiffConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
