//! Module browser_subagent::network::network_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NetworkParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NetworkParserUnit {
    config: NetworkParserConfig,
    active: bool,
}

impl NetworkParserUnit {
    #[must_use]
    pub const fn new(config: NetworkParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
