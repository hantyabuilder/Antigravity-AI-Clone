//! Module editor_core::diff::patch_revert.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatchRevertConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PatchRevertConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PatchRevertUnit {
    config: PatchRevertConfig,
    active: bool,
}

impl PatchRevertUnit {
    #[must_use]
    pub const fn new(config: PatchRevertConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
