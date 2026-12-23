//! Module lsp_client::completion::completion_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CompletionCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CompletionCodecUnit {
    config: CompletionCodecConfig,
    active: bool,
}

impl CompletionCodecUnit {
    #[must_use]
    pub const fn new(config: CompletionCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
