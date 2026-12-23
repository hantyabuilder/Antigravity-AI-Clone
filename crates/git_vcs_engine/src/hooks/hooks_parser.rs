//! Module git_vcs_engine::hooks::hooks_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HooksParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for HooksParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct HooksParserUnit {
    config: HooksParserConfig,
    active: bool,
}

impl HooksParserUnit {
    #[must_use]
    pub const fn new(config: HooksParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
