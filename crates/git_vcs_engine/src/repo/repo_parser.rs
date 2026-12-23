//! Module git_vcs_engine::repo::repo_parser.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoParserConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepoParserConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepoParserUnit {
    config: RepoParserConfig,
    active: bool,
}

impl RepoParserUnit {
    #[must_use]
    pub const fn new(config: RepoParserConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
