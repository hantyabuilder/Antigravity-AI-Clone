//! Module lsp_client::protocol::protocol_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ProtocolCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ProtocolCodecUnit {
    config: ProtocolCodecConfig,
    active: bool,
}

impl ProtocolCodecUnit {
    #[must_use]
    pub const fn new(config: ProtocolCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
