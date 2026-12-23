//! Module `codebase_intelligence::pagerank::pagerank_config`.
//!
//! Domain responsibility: PageRank damping factor, convergence epsilon,
//! iteration bounds, and personalization weights over the workspace symbol graph.

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};

/// Numerical and personalization settings for symbol importance PageRank scoring.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PageRankConfig {
    pub damping_factor: f64,
    pub max_iterations: usize,
    pub convergence_epsilon: f64,
    pub seed_file_boost: f64,
    pub normalize_scores: bool,
}

impl Default for PageRankConfig {
    fn default() -> Self {
        Self {
            damping_factor: 0.85,
            max_iterations: 40,
            convergence_epsilon: 1e-6,
            seed_file_boost: 4.0,
            normalize_scores: true,
        }
    }
}

impl PageRankConfig {
    /// Validates damping `(0, 1)`, positive convergence tolerance, and iteration ceiling.
    pub fn validate(&self) -> Result<()> {
        if !self.damping_factor.is_finite()
            || self.damping_factor <= 0.0
            || self.damping_factor >= 1.0
        {
            return Err(CodebaseIntelligenceError::InvalidState(
                "pagerank damping_factor must be finite in (0.0, 1.0)".to_owned(),
            ));
        }
        if self.max_iterations == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "pagerank max_iterations must be > 0".to_owned(),
            ));
        }
        if !self.convergence_epsilon.is_finite() || self.convergence_epsilon <= 0.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "pagerank convergence_epsilon must be finite and > 0".to_owned(),
            ));
        }
        if !self.seed_file_boost.is_finite() || self.seed_file_boost < 1.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "pagerank seed_file_boost must be finite and >= 1.0".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_pagerank_numerical_bounds() -> Result<()> {
        PageRankConfig::default().validate()?;
        let bad = PageRankConfig {
            damping_factor: 1.2,
            ..PageRankConfig::default()
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
