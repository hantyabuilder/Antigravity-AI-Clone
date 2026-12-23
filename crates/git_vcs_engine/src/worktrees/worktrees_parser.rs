//! Module git_vcs_engine::worktrees::worktrees_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorktreesParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for WorktreesParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct WorktreesParserUnit {
    config: WorktreesParserConfig,
    active: bool,
}

impl WorktreesParserUnit {
    #[must_use]
    pub const fn new(config: WorktreesParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
