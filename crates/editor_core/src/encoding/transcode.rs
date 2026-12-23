//! Module editor_core::encoding::transcode.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TranscodeConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TranscodeConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TranscodeUnit {
    config: TranscodeConfig,
    active: bool,
}

impl TranscodeUnit {
    #[must_use]
    pub const fn new(config: TranscodeConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
