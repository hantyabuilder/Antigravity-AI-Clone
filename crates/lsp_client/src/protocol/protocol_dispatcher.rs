//! Module lsp_client::protocol::protocol_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ProtocolDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ProtocolDispatcherUnit {
    config: ProtocolDispatcherConfig,
    active: bool,
}

impl ProtocolDispatcherUnit {
    #[must_use]
    pub const fn new(config: ProtocolDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
