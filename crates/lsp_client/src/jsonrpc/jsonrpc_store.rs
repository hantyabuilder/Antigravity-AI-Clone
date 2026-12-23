//! Module lsp_client::jsonrpc::jsonrpc_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonrpcStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for JsonrpcStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct JsonrpcStoreUnit {
    config: JsonrpcStoreConfig,
    active: bool,
}

impl JsonrpcStoreUnit {
    #[must_use]
    pub const fn new(config: JsonrpcStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
