//! Module codebase_intelligence::repomap::repomap_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepomapParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepomapParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepomapParserUnit {
    config: RepomapParserConfig,
    active: bool,
}

impl RepomapParserUnit {
    #[must_use]
    pub const fn new(config: RepomapParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
