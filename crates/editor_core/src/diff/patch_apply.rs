//! Module editor_core::diff::patch_apply.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatchApplyConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PatchApplyConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PatchApplyUnit {
    config: PatchApplyConfig,
    active: bool,
}

impl PatchApplyUnit {
    #[must_use]
    pub const fn new(config: PatchApplyConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
