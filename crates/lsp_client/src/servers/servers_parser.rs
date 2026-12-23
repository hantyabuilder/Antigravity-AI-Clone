//! Module lsp_client::servers::servers_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServersParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ServersParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ServersParserUnit {
    config: ServersParserConfig,
    active: bool,
}

impl ServersParserUnit {
    #[must_use]
    pub const fn new(config: ServersParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
