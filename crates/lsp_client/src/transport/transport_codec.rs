//! Module lsp_client::transport::transport_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for TransportCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct TransportCodecUnit {
    config: TransportCodecConfig,
    active: bool,
}

impl TransportCodecUnit {
    #[must_use]
    pub const fn new(config: TransportCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
