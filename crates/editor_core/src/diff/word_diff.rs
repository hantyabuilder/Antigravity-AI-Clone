//! Module editor_core::diff::word_diff.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordDiffConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WordDiffConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WordDiffUnit {
    config: WordDiffConfig,
    active: bool,
}

impl WordDiffUnit {
    #[must_use]
    pub const fn new(config: WordDiffConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
