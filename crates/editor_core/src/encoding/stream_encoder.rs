//! Module editor_core::encoding::stream_encoder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamEncoderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for StreamEncoderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct StreamEncoderUnit {
    config: StreamEncoderConfig,
    active: bool,
}

impl StreamEncoderUnit {
    #[must_use]
    pub const fn new(config: StreamEncoderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
