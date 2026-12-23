//! Module editor_core::diff::inline_diff.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InlineDiffConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for InlineDiffConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct InlineDiffUnit {
    config: InlineDiffConfig,
    active: bool,
}

impl InlineDiffUnit {
    #[must_use]
    pub const fn new(config: InlineDiffConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
