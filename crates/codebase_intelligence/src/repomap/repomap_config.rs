//! Module `codebase_intelligence::repomap::repomap_config`.
//!
//! Domain responsibility: runtime configuration presets, PageRank damping and
//! file-affinity boost tuning, and path exclusion matching for RepoMap pruning.

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};

use super::repomap_types::{RepoMapConfig, RepoMapDetailLevel};

/// Tuning weights shaping PageRank importance and active-editor symbol boosts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RepoMapRuntimeConfig {
    pub base: RepoMapConfig,
    pub pagerank_damping: f64,
    pub pagerank_iterations: usize,
    pub active_file_multiplier: f64,
    pub excluded_path_globs: Vec<String>,
}

impl Default for RepoMapRuntimeConfig {
    fn default() -> Self {
        Self {
            base: RepoMapConfig::default(),
            pagerank_damping: 0.85,
            pagerank_iterations: 20,
            active_file_multiplier: 3.0,
            excluded_path_globs: vec![
                "target/**".to_owned(),
                "node_modules/**".to_owned(),
                "dist/**".to_owned(),
            ],
        }
    }
}

impl RepoMapRuntimeConfig {
    /// Preset tuned for compact local models (e.g., 4k–8k context windows).
    #[must_use]
    pub fn compact_local() -> Self {
        Self {
            base: RepoMapConfig {
                max_tokens: 768,
                max_symbols_per_file: 10,
                detail_level: RepoMapDetailLevel::FileOutlineOnly,
                ..RepoMapConfig::default()
            },
            ..Self::default()
        }
    }

    /// Preset tuned for frontier cloud models with generous repository budgets.
    #[must_use]
    pub fn frontier_wide() -> Self {
        Self {
            base: RepoMapConfig {
                max_tokens: 4_096,
                max_symbols_per_file: 40,
                detail_level: RepoMapDetailLevel::FullSignatures,
                ..RepoMapConfig::default()
            },
            ..Self::default()
        }
    }

    /// Validates base config and PageRank numerical stability bounds.
    pub fn validate(&self) -> Result<()> {
        self.base.validate()?;
        if !self.pagerank_damping.is_finite()
            || self.pagerank_damping <= 0.0
            || self.pagerank_damping >= 1.0
        {
            return Err(CodebaseIntelligenceError::InvalidState(
                "pagerank_damping must be finite within (0.0, 1.0)".to_owned(),
            ));
        }
        if self.pagerank_iterations == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "pagerank_iterations must be greater than zero".to_owned(),
            ));
        }
        if !self.active_file_multiplier.is_finite() || self.active_file_multiplier < 1.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "active_file_multiplier must be finite and >= 1.0".to_owned(),
            ));
        }
        Ok(())
    }

    /// Returns `true` if `path` matches any configured exclusion glob prefix.
    #[must_use]
    pub fn is_excluded(&self, path: &str) -> bool {
        let norm = path.replace('\\', "/");
        if self.base.exclude_tests
            && (norm.contains("/tests/") || norm.ends_with("_test.rs") || norm.ends_with(".test.ts"))
        {
            return true;
        }
        self.excluded_path_globs
            .iter()
            .any(|glob| norm.starts_with(glob.trim_end_matches('*')))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_presets_damping_and_path_exclusions() -> Result<()> {
        RepoMapRuntimeConfig::compact_local().validate()?;
        RepoMapRuntimeConfig::frontier_wide().validate()?;

        let cfg = RepoMapRuntimeConfig::default();
        assert!(cfg.is_excluded("target/release/build.rs"));
        assert!(cfg.is_excluded("crates/editor_core/tests/integration.rs"));
        assert!(!cfg.is_excluded("crates/editor_core/src/lib.rs"));

        let bad = RepoMapRuntimeConfig {
            pagerank_damping: 1.0,
            ..cfg
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
