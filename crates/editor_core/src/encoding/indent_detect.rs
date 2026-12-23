//! Module editor_core::encoding::indent_detect.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndentDetectConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for IndentDetectConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct IndentDetectUnit {
    config: IndentDetectConfig,
    active: bool,
}

impl IndentDetectUnit {
    #[must_use]
    pub const fn new(config: IndentDetectConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
