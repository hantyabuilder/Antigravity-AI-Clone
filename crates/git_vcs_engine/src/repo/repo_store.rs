//! Module git_vcs_engine::repo::repo_store.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoStoreConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepoStoreConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepoStoreUnit {
    config: RepoStoreConfig,
    active: bool,
}

impl RepoStoreUnit {
    #[must_use]
    pub const fn new(config: RepoStoreConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
