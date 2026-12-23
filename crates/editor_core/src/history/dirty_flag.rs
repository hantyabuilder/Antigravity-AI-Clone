//! Module editor_core::history::dirty_flag.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirtyFlagConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DirtyFlagConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DirtyFlagUnit {
    config: DirtyFlagConfig,
    active: bool,
}

impl DirtyFlagUnit {
    #[must_use]
    pub const fn new(config: DirtyFlagConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
