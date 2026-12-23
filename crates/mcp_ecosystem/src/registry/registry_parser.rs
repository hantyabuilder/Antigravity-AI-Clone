//! Module mcp_ecosystem::registry::registry_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistryParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RegistryParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RegistryParserUnit {
    config: RegistryParserConfig,
    active: bool,
}

impl RegistryParserUnit {
    #[must_use]
    pub const fn new(config: RegistryParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
