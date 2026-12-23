//! Module editor_core::encoding::stream_decoder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamDecoderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for StreamDecoderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct StreamDecoderUnit {
    config: StreamDecoderConfig,
    active: bool,
}

impl StreamDecoderUnit {
    #[must_use]
    pub const fn new(config: StreamDecoderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
