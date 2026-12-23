//! Module browser_subagent::qa_runner::qa_runner_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaRunnerParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for QaRunnerParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct QaRunnerParserUnit {
    config: QaRunnerParserConfig,
    active: bool,
}

impl QaRunnerParserUnit {
    #[must_use]
    pub const fn new(config: QaRunnerParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
