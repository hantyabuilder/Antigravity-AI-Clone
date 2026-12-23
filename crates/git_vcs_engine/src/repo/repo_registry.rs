//! Module git_vcs_engine::repo::repo_registry.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoRegistryConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepoRegistryConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepoRegistryUnit {
    config: RepoRegistryConfig,
    active: bool,
}

impl RepoRegistryUnit {
    #[must_use]
    pub const fn new(config: RepoRegistryConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
