//! Module git_vcs_engine::repo::repo_validator.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoValidatorConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepoValidatorConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepoValidatorUnit {
    config: RepoValidatorConfig,
    active: bool,
}

impl RepoValidatorUnit {
    #[must_use]
    pub const fn new(config: RepoValidatorConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
