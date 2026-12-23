//! Module lsp_client::jsonrpc::jsonrpc_dispatcher.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonrpcDispatcherConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for JsonrpcDispatcherConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct JsonrpcDispatcherUnit {
    config: JsonrpcDispatcherConfig,
    active: bool,
}

impl JsonrpcDispatcherUnit {
    #[must_use]
    pub const fn new(config: JsonrpcDispatcherConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
