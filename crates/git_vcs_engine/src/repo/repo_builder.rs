//! Module git_vcs_engine::repo::repo_builder.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoBuilderConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepoBuilderConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepoBuilderUnit {
    config: RepoBuilderConfig,
    active: bool,
}

impl RepoBuilderUnit {
    #[must_use]
    pub const fn new(config: RepoBuilderConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
