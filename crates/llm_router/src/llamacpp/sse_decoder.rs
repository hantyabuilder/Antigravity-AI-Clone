//! Module llm_router::llamacpp::sse_decoder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SseDecoderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for SseDecoderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct SseDecoderUnit {
    config: SseDecoderConfig,
    active: bool,
}

impl SseDecoderUnit {
    #[must_use]
    pub const fn new(config: SseDecoderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
