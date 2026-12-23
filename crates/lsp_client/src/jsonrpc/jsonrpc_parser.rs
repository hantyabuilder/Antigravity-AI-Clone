//! Module lsp_client::jsonrpc::jsonrpc_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonrpcParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for JsonrpcParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct JsonrpcParserUnit {
    config: JsonrpcParserConfig,
    active: bool,
}

impl JsonrpcParserUnit {
    #[must_use]
    pub const fn new(config: JsonrpcParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
