//! Module lsp_client::servers::servers_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServersCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ServersCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ServersCodecUnit {
    config: ServersCodecConfig,
    active: bool,
}

impl ServersCodecUnit {
    #[must_use]
    pub const fn new(config: ServersCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
