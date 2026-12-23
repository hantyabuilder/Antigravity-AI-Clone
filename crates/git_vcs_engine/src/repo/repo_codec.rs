//! Module git_vcs_engine::repo::repo_codec.
//! Domain responsibility: automated standalone runtime component.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoCodecConfig {
    pub enabled: bool,
    pub max_capacity: usize,
}

impl Default for RepoCodecConfig {
    fn default() -> Self {
        Self { enabled: true, max_capacity: 1024 }
    }
}

#[derive(Debug, Clone)]
pub struct RepoCodecUnit {
    config: RepoCodecConfig,
    active: bool,
}

impl RepoCodecUnit {
    #[must_use]
    pub const fn new(config: RepoCodecConfig) -> Self {
        Self { active: config.enabled, config }
    }
}
