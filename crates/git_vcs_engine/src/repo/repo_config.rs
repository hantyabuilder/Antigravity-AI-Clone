//! Module `git_vcs_engine::repo::repo_config`.
//!
//! Domain responsibility: repository discovery options, status refresh caps,
//! submodule traversal toggles, and protected branch guards for `git_vcs_engine`.

use serde::{Deserialize, Serialize};

use crate::error::{GitVcsEngineError, Result};
use crate::repo::repo_types::RepoDiscoveryOptions;

/// Top-level configuration governing pure-Rust `gix` repository inspections.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoConfig {
    pub discovery: RepoDiscoveryOptions,
    pub max_status_entries: usize,
    pub follow_submodules: bool,
    pub protected_branches: Vec<String>,
    pub default_remote_name: String,
}

impl Default for RepoConfig {
    fn default() -> Self {
        Self {
            discovery: RepoDiscoveryOptions::default(),
            max_status_entries: 10_000,
            follow_submodules: false,
            protected_branches: vec!["main".to_owned(), "master".to_owned()],
            default_remote_name: "origin".to_owned(),
        }
    }
}

impl RepoConfig {
    /// Validates discovery paths, status scan limits, and non-empty remote name.
    pub fn validate(&self) -> Result<()> {
        self.discovery.validate()?;
        if self.max_status_entries == 0 || self.default_remote_name.trim().is_empty() {
            return Err(GitVcsEngineError::InvalidState(
                "repo max_status_entries must be > 0 and default_remote_name non-empty".to_owned(),
            ));
        }
        Ok(())
    }

    /// Returns `true` when automated agent commits or force-rewrites must avoid `branch`.
    #[must_use]
    pub fn is_protected_branch(&self, branch: &str) -> bool {
        let short = branch.strip_prefix("refs/heads/").unwrap_or(branch);
        self.protected_branches.iter().any(|b| b == short)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_repo_config_and_protected_branch_guard() -> Result<()> {
        let cfg = RepoConfig::default();
        cfg.validate()?;
        assert!(cfg.is_protected_branch("refs/heads/main"));
        assert!(!cfg.is_protected_branch("feat/slice-68"));

        let bad = RepoConfig {
            max_status_entries: 0,
            ..cfg
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
