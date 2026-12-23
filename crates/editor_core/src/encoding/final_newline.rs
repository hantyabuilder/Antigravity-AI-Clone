//! Module editor_core::encoding::final_newline.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinalNewlineConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for FinalNewlineConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct FinalNewlineUnit {
    config: FinalNewlineConfig,
    active: bool,
}

impl FinalNewlineUnit {
    #[must_use]
    pub const fn new(config: FinalNewlineConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
