//! Module lsp_client::protocol::protocol_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ProtocolExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ProtocolExecutorUnit {
    config: ProtocolExecutorConfig,
    active: bool,
}

impl ProtocolExecutorUnit {
    #[must_use]
    pub const fn new(config: ProtocolExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
