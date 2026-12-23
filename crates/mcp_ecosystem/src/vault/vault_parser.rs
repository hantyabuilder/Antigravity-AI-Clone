//! Module mcp_ecosystem::vault::vault_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VaultParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for VaultParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct VaultParserUnit {
    config: VaultParserConfig,
    active: bool,
}

impl VaultParserUnit {
    #[must_use]
    pub const fn new(config: VaultParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
