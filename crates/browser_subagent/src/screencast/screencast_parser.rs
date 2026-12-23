//! Module browser_subagent::screencast::screencast_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreencastParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for ScreencastParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct ScreencastParserUnit {
    config: ScreencastParserConfig,
    active: bool,
}

impl ScreencastParserUnit {
    #[must_use]
    pub const fn new(config: ScreencastParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
