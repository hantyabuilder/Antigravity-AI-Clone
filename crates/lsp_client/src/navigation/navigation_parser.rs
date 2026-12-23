//! Module lsp_client::navigation::navigation_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for NavigationParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct NavigationParserUnit {
    config: NavigationParserConfig,
    active: bool,
}

impl NavigationParserUnit {
    #[must_use]
    pub const fn new(config: NavigationParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
