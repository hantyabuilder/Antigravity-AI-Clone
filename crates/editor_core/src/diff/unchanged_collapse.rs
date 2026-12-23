//! Module editor_core::diff::unchanged_collapse.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnchangedCollapseConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for UnchangedCollapseConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct UnchangedCollapseUnit {
    config: UnchangedCollapseConfig,
    active: bool,
}

impl UnchangedCollapseUnit {
    #[must_use]
    pub const fn new(config: UnchangedCollapseConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
