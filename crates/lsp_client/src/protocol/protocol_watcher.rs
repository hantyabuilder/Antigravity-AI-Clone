//! Module lsp_client::protocol::protocol_watcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolWatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ProtocolWatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ProtocolWatcherUnit {
    config: ProtocolWatcherConfig,
    active: bool,
}

impl ProtocolWatcherUnit {
    #[must_use]
    pub const fn new(config: ProtocolWatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
