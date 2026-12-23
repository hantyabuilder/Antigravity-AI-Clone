//! Module git_vcs_engine::diff_engine::diff_engine_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffEngineParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for DiffEngineParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct DiffEngineParserUnit {
    config: DiffEngineParserConfig,
    active: bool,
}

impl DiffEngineParserUnit {
    #[must_use]
    pub const fn new(config: DiffEngineParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
