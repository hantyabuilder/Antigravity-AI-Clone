//! Module lsp_client::protocol::protocol_scheduler.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolSchedulerConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ProtocolSchedulerConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ProtocolSchedulerUnit {
    config: ProtocolSchedulerConfig,
    active: bool,
}

impl ProtocolSchedulerUnit {
    #[must_use]
    pub const fn new(config: ProtocolSchedulerConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
