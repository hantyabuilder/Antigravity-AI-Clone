//! Module git_vcs_engine::repo::repo_executor.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoExecutorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepoExecutorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepoExecutorUnit {
    config: RepoExecutorConfig,
    active: bool,
}

impl RepoExecutorUnit {
    #[must_use]
    pub const fn new(config: RepoExecutorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
