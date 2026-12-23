//! Module git_vcs_engine::checkpoints::checkpoints_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointsParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for CheckpointsParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct CheckpointsParserUnit {
    config: CheckpointsParserConfig,
    active: bool,
}

impl CheckpointsParserUnit {
    #[must_use]
    pub const fn new(config: CheckpointsParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
