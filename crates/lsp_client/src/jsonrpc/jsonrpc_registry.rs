//! Module lsp_client::jsonrpc::jsonrpc_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonrpcRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for JsonrpcRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct JsonrpcRegistryUnit {
    config: JsonrpcRegistryConfig,
    active: bool,
}

impl JsonrpcRegistryUnit {
    #[must_use]
    pub const fn new(config: JsonrpcRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
