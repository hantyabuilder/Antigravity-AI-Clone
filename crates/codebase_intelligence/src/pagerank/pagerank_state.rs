//! Module `codebase_intelligence::pagerank::pagerank_state`.
//!
//! Domain responsibility: iterative PageRank solver state tracking convergence
//! residuals, completed iterations, damping snapshot, and staleness relative to
//! the symbol graph epoch.

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::pagerank::pagerank_config::PageRankConfig;

/// Convergence status of the most recent PageRank power-iteration run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PageRankConvergence {
    #[default]
    NotRun,
    Converged,
    ReachedMaxIterations,
    StaleGraphChanged,
}

/// Live solver state and last convergence telemetry for RepoMap ranking.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PageRankState {
    pub status: PageRankConvergence,
    pub damping: f64,
    pub iterations_executed: usize,
    pub final_l1_delta: f64,
    pub ranked_symbol_count: usize,
    pub computed_at_graph_epoch: u64,
}

impl PageRankState {
    /// Initializes solver state seeded from `config`.
    pub fn from_config(config: &PageRankConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            status: PageRankConvergence::NotRun,
            damping: config.damping_factor,
            iterations_executed: 0,
            final_l1_delta: 0.0,
            ranked_symbol_count: 0,
            computed_at_graph_epoch: 0,
        })
    }

    /// Records the result of a power-iteration pass on `graph_epoch`.
    pub fn record_solve(
        &mut self,
        graph_epoch: u64,
        iterations: usize,
        final_l1_delta: f64,
        tolerance: f64,
        ranked_symbol_count: usize,
    ) {
        self.computed_at_graph_epoch = graph_epoch;
        self.iterations_executed = iterations;
        self.final_l1_delta = final_l1_delta;
        self.ranked_symbol_count = ranked_symbol_count;
        self.status = if final_l1_delta <= tolerance {
            PageRankConvergence::Converged
        } else {
            PageRankConvergence::ReachedMaxIterations
        };
    }

    /// Marks cached centrality scores stale when `current_graph_epoch` advances.
    pub fn sync_graph_epoch(&mut self, current_graph_epoch: u64) {
        if current_graph_epoch > self.computed_at_graph_epoch && self.status != PageRankConvergence::NotRun {
            self.status = PageRankConvergence::StaleGraphChanged;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_convergence_and_graph_epoch_staleness() {
        let cfg = PageRankConfig::default();
        let mut st = PageRankState::from_config(&cfg).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            state.record_solve(3, 18, 1e-6, cfg.convergence_tolerance, 450);
            assert_eq!(state.status, PageRankConvergence::Converged);
            state.sync_graph_epoch(4);
            assert_eq!(state.status, PageRankConvergence::StaleGraphChanged);
        }
    }
}
