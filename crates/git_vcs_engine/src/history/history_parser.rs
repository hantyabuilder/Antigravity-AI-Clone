//! Module git_vcs_engine::history::history_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HistoryParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HistoryParserUnit {
    config: HistoryParserConfig,
    active: bool,
}

impl HistoryParserUnit {
    #[must_use]
    pub const fn new(config: HistoryParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
