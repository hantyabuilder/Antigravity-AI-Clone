//! Module lsp_client::jsonrpc::jsonrpc_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonrpcBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for JsonrpcBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct JsonrpcBuilderUnit {
    config: JsonrpcBuilderConfig,
    active: bool,
}

impl JsonrpcBuilderUnit {
    #[must_use]
    pub const fn new(config: JsonrpcBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
