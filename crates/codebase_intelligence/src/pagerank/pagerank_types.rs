//! Module `codebase_intelligence::pagerank::pagerank_types`.
//!
//! Domain responsibility: typed symbol-graph edge weights, Personalized
//! PageRank configuration validation, and deterministic ranked result entries.

use crate::error::{CodebaseIntelligenceError, Result};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;

/// Canonical graph vertex identifying a file or symbol in a repository.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SymbolNodeKey {
    pub path: String,
    pub symbol: Option<String>,
}

impl SymbolNodeKey {
    /// Creates a file-level node key.
    #[must_use]
    pub fn file(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            symbol: None,
        }
    }

    /// Creates a symbol-level node key anchored inside `path`.
    #[must_use]
    pub fn symbol(path: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            symbol: Some(name.into()),
        }
    }
}

/// Semantic edge kind connecting symbols/files inside the RepoMap graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EdgeKind {
    Defines,
    Calls,
    Imports,
    Implements,
    References,
}

impl EdgeKind {
    /// Default importance weight multiplier used during PageRank transition scoring.
    #[must_use]
    pub fn default_weight(self) -> f64 {
        match self {
            Self::Defines => 1.5,
            Self::Implements => 1.35,
            Self::Calls => 1.25,
            Self::Imports => 1.0,
            Self::References => 0.75,
        }
    }
}

/// Convergence and weighting configuration for Personalized PageRank.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RankConfig {
    /// Random-walk continuation probability (typical range `0.75..=0.90`).
    pub damping: f64,
    /// L1 norm delta threshold triggering early convergence exit.
    pub epsilon: f64,
    /// Hard cap on power-iteration sweeps.
    pub max_iterations: usize,
    /// Personalization weight multiplier applied to active/open editor files.
    pub active_file_boost: f64,
}

impl Default for RankConfig {
    fn default() -> Self {
        Self {
            damping: 0.85,
            epsilon: 1e-6,
            max_iterations: 64,
            active_file_boost: 3.0,
        }
    }
}

impl RankConfig {
    /// Validates damping, convergence tolerance, and iteration bounds.
    pub fn validate(&self) -> Result<()> {
        if !self.damping.is_finite() || self.damping <= 0.0 || self.damping >= 1.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "PageRank damping must be strictly between 0.0 and 1.0".to_owned(),
            ));
        }
        if !self.epsilon.is_finite() || self.epsilon <= 0.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "PageRank epsilon must be positive and finite".to_owned(),
            ));
        }
        if self.max_iterations == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "PageRank max_iterations must be greater than zero".to_owned(),
            ));
        }
        if !self.active_file_boost.is_finite() || self.active_file_boost < 1.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "PageRank active_file_boost must be >= 1.0".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Scored vertex emitted after Personalized PageRank converges.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RankedEntry {
    pub key: SymbolNodeKey,
    pub score: f64,
    pub in_degree: usize,
    pub out_degree: usize,
}

impl RankedEntry {
    /// Deterministic descending score comparator breaking ties lexicographically.
    #[must_use]
    pub fn cmp_desc(&self, other: &Self) -> Ordering {
        other
            .score
            .partial_cmp(&self.score)
            .unwrap_or(Ordering::Equal)
            .then_with(|| self.key.cmp(&other.key))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_config_and_orders_deterministically() -> Result<()> {
        RankConfig::default().validate()?;
        let bad = RankConfig {
            damping: 1.0,
            ..RankConfig::default()
        };
        assert!(bad.validate().is_err());

        let mut entries = vec![
            RankedEntry {
                key: SymbolNodeKey::file("b.rs"),
                score: 0.4,
                in_degree: 2,
                out_degree: 1,
            },
            RankedEntry {
                key: SymbolNodeKey::file("a.rs"),
                score: 0.4,
                in_degree: 2,
                out_degree: 1,
            },
            RankedEntry {
                key: SymbolNodeKey::file("c.rs"),
                score: 0.9,
                in_degree: 5,
                out_degree: 2,
            },
        ];
        entries.sort_by(RankedEntry::cmp_desc);
        assert_eq!(entries[0].key.path, "c.rs");
        assert_eq!(entries[1].key.path, "a.rs");
        assert_eq!(entries[2].key.path, "b.rs");
        Ok(())
    }
}
