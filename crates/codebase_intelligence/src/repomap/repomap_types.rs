//! Module `codebase_intelligence::repomap::repomap_types`.
//!
//! Domain responsibility: compression profiles, file grouping summaries, token
//! allocation breakdowns, and exclusion filters for [`super::repomap_engine::RepoMapEngine`].

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};

/// Preset token-compression aggressiveness tuned to prompt budget size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepoMapDetailLevel {
    FullSignatures,
    #[default]
    CompactTypesAndFns,
    FileOutlineOnly,
}

/// Configuration controlling RepoMap construction and token accounting.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoMapConfig {
    pub max_tokens: usize,
    pub chars_per_token: usize,
    pub max_symbols_per_file: usize,
    pub detail_level: RepoMapDetailLevel,
    pub boost_active_files: bool,
    pub exclude_tests: bool,
}

impl Default for RepoMapConfig {
    fn default() -> Self {
        Self {
            max_tokens: 2_048,
            chars_per_token: 4,
            max_symbols_per_file: 24,
            detail_level: RepoMapDetailLevel::CompactTypesAndFns,
            boost_active_files: true,
            exclude_tests: true,
        }
    }
}

impl RepoMapConfig {
    /// Validates non-zero token budget and symbol caps.
    pub fn validate(&self) -> Result<()> {
        if self.max_tokens == 0 || self.chars_per_token == 0 || self.max_symbols_per_file == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "RepoMap token budget, chars_per_token, and max_symbols_per_file must be > 0"
                    .to_owned(),
            ));
        }
        Ok(())
    }
}

/// Grouped per-file entry emitted inside a structured RepoMap payload.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RepoMapFileGroup {
    pub file_path: String,
    pub aggregate_rank: f64,
    pub symbol_lines: Vec<String>,
    pub truncated_symbols: usize,
}

/// Token utilization breakdown comparing requested vs allocated RepoMap size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct RepoMapBudgetReport {
    pub candidate_files: usize,
    pub candidate_symbols: usize,
    pub included_files: usize,
    pub included_symbols: usize,
    pub budget_tokens: usize,
    pub used_tokens: usize,
}

impl RepoMapBudgetReport {
    /// Percentage of the RepoMap token budget consumed (`0..=100`).
    #[must_use]
    pub fn utilization_pct(&self) -> u8 {
        if self.budget_tokens == 0 {
            return 0;
        }
        let capped = self.used_tokens.min(self.budget_tokens);
        u8::try_from((capped.saturating_mul(100)) / self.budget_tokens).unwrap_or(100)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_repomap_config_and_budget_utilization() -> Result<()> {
        RepoMapConfig::default().validate()?;
        let bad = RepoMapConfig {
            max_tokens: 0,
            ..RepoMapConfig::default()
        };
        assert!(bad.validate().is_err());

        let report = RepoMapBudgetReport {
            candidate_files: 40,
            candidate_symbols: 300,
            included_files: 18,
            included_symbols: 95,
            budget_tokens: 2_000,
            used_tokens: 1_500,
        };
        assert_eq!(report.utilization_pct(), 75);
        Ok(())
    }
}
