//! Module editor_core::encoding::encoding_detect.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncodingDetectConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for EncodingDetectConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct EncodingDetectUnit {
    config: EncodingDetectConfig,
    active: bool,
}

impl EncodingDetectUnit {
    #[must_use]
    pub const fn new(config: EncodingDetectConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
