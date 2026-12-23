//! Module codebase_intelligence::hybrid_search::hybrid_search_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HybridSearchParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HybridSearchParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HybridSearchParserUnit {
    config: HybridSearchParserConfig,
    active: bool,
}

impl HybridSearchParserUnit {
    #[must_use]
    pub const fn new(config: HybridSearchParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
