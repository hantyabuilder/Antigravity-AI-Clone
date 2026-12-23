//! Module lsp_client::jsonrpc::jsonrpc_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonrpcExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for JsonrpcExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct JsonrpcExecutorUnit {
    config: JsonrpcExecutorConfig,
    active: bool,
}

impl JsonrpcExecutorUnit {
    #[must_use]
    pub const fn new(config: JsonrpcExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
