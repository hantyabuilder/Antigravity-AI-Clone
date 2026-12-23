//! Module mcp_ecosystem::host::host_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HostParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HostParserUnit {
    config: HostParserConfig,
    active: bool,
}

impl HostParserUnit {
    #[must_use]
    pub const fn new(config: HostParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
