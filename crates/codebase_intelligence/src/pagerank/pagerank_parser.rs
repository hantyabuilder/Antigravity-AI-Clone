//! Module codebase_intelligence::pagerank::pagerank_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PagerankParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for PagerankParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct PagerankParserUnit {
    config: PagerankParserConfig,
    active: bool,
}

impl PagerankParserUnit {
    #[must_use]
    pub const fn new(config: PagerankParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
