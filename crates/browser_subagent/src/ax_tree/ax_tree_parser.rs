//! Module browser_subagent::ax_tree::ax_tree_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AxTreeParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for AxTreeParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct AxTreeParserUnit {
    config: AxTreeParserConfig,
    active: bool,
}

impl AxTreeParserUnit {
    #[must_use]
    pub const fn new(config: AxTreeParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
