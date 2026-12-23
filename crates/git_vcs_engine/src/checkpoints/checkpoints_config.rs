//! Module `git_vcs_engine::checkpoints::checkpoints_config`.
//!
//! Domain responsibility: shadow-checkpoint policy configuration, ref namespace
//! validation, file-exclusion matching, and snapshot retention pruning rules.

use crate::error::{GitVcsEngineError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Retention and safety configuration for automatic Git shadow checkpoints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointsConfig {
    /// Ref prefix isolating agent checkpoints from user branches/tags.
    pub ref_prefix: String,
    /// Maximum checkpoints retained per workspace session.
    pub max_snapshots: usize,
    /// Maximum snapshot age in seconds before automatic garbage collection.
    pub max_age_secs: u64,
    /// Maximum size of any single tracked file included in a checkpoint.
    pub max_file_bytes: usize,
    /// Relative path prefixes or extensions skipped during snapshot capture.
    pub excluded_patterns: Vec<String>,
    /// Automatically create a checkpoint before applying agent edits.
    pub auto_capture_before_edit: bool,
}

impl Default for CheckpointsConfig {
    fn default() -> Self {
        Self {
            ref_prefix: "refs/antigravity/checkpoints/".to_owned(),
            max_snapshots: 200,
            max_age_secs: 7 * 24 * 3600,
            max_file_bytes: 10 * 1024 * 1024,
            excluded_patterns: vec![
                "target/".to_owned(),
                "node_modules/".to_owned(),
                ".git/".to_owned(),
                "dist/".to_owned(),
                ".env".to_owned(),
            ],
            auto_capture_before_edit: true,
        }
    }
}

impl CheckpointsConfig {
    /// Validates ref namespace and retention invariants.
    pub fn validate(&self) -> Result<()> {
        if !self.ref_prefix.starts_with("refs/") || !self.ref_prefix.ends_with('/') {
            return Err(GitVcsEngineError::InvalidState(
                "checkpoint ref_prefix must start with 'refs/' and end with '/'".to_owned(),
            ));
        }
        if self.ref_prefix.starts_with("refs/heads/") || self.ref_prefix.starts_with("refs/tags/") {
            return Err(GitVcsEngineError::InvalidState(
                "checkpoint ref_prefix must not overlap user branches or tags".to_owned(),
            ));
        }
        if self.max_snapshots == 0 || self.max_file_bytes == 0 {
            return Err(GitVcsEngineError::InvalidState(
                "max_snapshots and max_file_bytes must be greater than zero".to_owned(),
            ));
        }
        debug!(
            target: "git_vcs_engine",
            prefix = %self.ref_prefix,
            max_snapshots = self.max_snapshots,
            "validated CheckpointsConfig"
        );
        Ok(())
    }

    /// Formats a sanitized shadow ref path for a given session and sequence number.
    pub fn build_ref_name(&self, session_id: &str, sequence: u64) -> Result<String> {
        self.validate()?;
        let clean: String = session_id
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
            .collect();
        if clean.is_empty() {
            return Err(GitVcsEngineError::InvalidState(
                "session_id produced an empty checkpoint ref segment".to_owned(),
            ));
        }
        Ok(format!("{}{clean}/{sequence:06}", self.ref_prefix))
    }

    /// Returns true if a workspace-relative path should be excluded from snapshots.
    #[must_use]
    pub fn is_excluded(&self, relative_path: &str) -> bool {
        let norm = relative_path.replace('\\', "/");
        let trimmed = norm.trim_start_matches("./");
        for pat in &self.excluded_patterns {
            if pat.ends_with('/') {
                if trimmed.starts_with(pat) || trimmed.contains(&format!("/{pat}")) {
                    return true;
                }
            } else if trimmed == pat
                || trimmed.ends_with(&format!("/{pat}"))
                || trimmed.starts_with(&format!("{pat}."))
            {
                return true;
            }
        }
        false
    }

    /// Computes which checkpoint timestamps (oldest-first) should be pruned given `now_secs`.
    #[must_use]
    pub fn select_prunable(&self, created_at_secs: &[u64], now_secs: u64) -> Vec<usize> {
        let mut to_prune = Vec::new();
        let mut kept = Vec::new();

        for (idx, &ts) in created_at_secs.iter().enumerate() {
            let age = now_secs.saturating_sub(ts);
            if self.max_age_secs > 0 && age > self.max_age_secs {
                to_prune.push(idx);
            } else {
                kept.push((idx, ts));
            }
        }

        if kept.len() > self.max_snapshots {
            kept.sort_by_key(|&(_, ts)| ts);
            let excess = kept.len() - self.max_snapshots;
            for (idx, _) in kept.into_iter().take(excess) {
                to_prune.push(idx);
            }
        }

        to_prune.sort_unstable();
        to_prune.dedup();
        to_prune
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_namespace_and_builds_refs() -> Result<()> {
        let cfg = CheckpointsConfig::default();
        assert_eq!(
            cfg.build_ref_name("sess:01/alpha", 7)?,
            "refs/antigravity/checkpoints/sess01alpha/000007"
        );

        let bad = CheckpointsConfig {
            ref_prefix: "refs/heads/agent/".to_owned(),
            ..CheckpointsConfig::default()
        };
        assert!(bad.validate().is_err());
        Ok(())
    }

    #[test]
    fn excludes_build_artifacts_and_prunes_oldest() {
        let cfg = CheckpointsConfig {
            max_snapshots: 2,
            max_age_secs: 100,
            ..CheckpointsConfig::default()
        };
        assert!(cfg.is_excluded("target/debug/app"));
        assert!(cfg.is_excluded("apps/web/node_modules/react/index.js"));
        assert!(cfg.is_excluded(".env.local"));
        assert!(!cfg.is_excluded("crates/editor_core/src/lib.rs"));

        let pruned = cfg.select_prunable(&[10, 120, 150, 180], 200);
        // idx 0 (ts 10) expired; of remaining [120,150,180] keep 2 newest => prune idx 1.
        assert_eq!(pruned, vec![0, 1]);
    }
}
