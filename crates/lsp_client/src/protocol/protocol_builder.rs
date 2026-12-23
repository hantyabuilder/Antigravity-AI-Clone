//! Module lsp_client::protocol::protocol_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ProtocolBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ProtocolBuilderUnit {
    config: ProtocolBuilderConfig,
    active: bool,
}

impl ProtocolBuilderUnit {
    #[must_use]
    pub const fn new(config: ProtocolBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
