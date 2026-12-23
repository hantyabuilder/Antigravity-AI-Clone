//! Module lsp_client::jsonrpc::jsonrpc_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonrpcValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for JsonrpcValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct JsonrpcValidatorUnit {
    config: JsonrpcValidatorConfig,
    active: bool,
}

impl JsonrpcValidatorUnit {
    #[must_use]
    pub const fn new(config: JsonrpcValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
