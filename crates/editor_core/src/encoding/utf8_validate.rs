//! Module editor_core::encoding::utf8_validate.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Utf8ValidateConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for Utf8ValidateConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct Utf8ValidateUnit {
    config: Utf8ValidateConfig,
    active: bool,
}

impl Utf8ValidateUnit {
    #[must_use]
    pub const fn new(config: Utf8ValidateConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
