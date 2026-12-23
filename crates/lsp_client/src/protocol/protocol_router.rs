//! Module lsp_client::protocol::protocol_router.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolRouterConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ProtocolRouterConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ProtocolRouterUnit {
    config: ProtocolRouterConfig,
    active: bool,
}

impl ProtocolRouterUnit {
    #[must_use]
    pub const fn new(config: ProtocolRouterConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
