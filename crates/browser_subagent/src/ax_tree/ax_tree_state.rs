//! Module `browser_subagent::ax_tree::ax_tree_state`.
//!
//! Domain responsibility: cached DOM accessibility snapshot epoch, interactive
//! element index lookup count, and compaction stats across browser turns.

use serde::{Deserialize, Serialize};

use crate::ax_tree::ax_tree_config::AxTreeConfig;
use crate::ax_tree::ax_tree_types::AxCompactionStats;
use crate::error::Result;

/// Live accessibility snapshot state tracked between browser action steps.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct AxTreeState {
    pub snapshot_epoch: u64,
    pub active_frame_url: String,
    pub last_stats: AxCompactionStats,
    pub stale_needs_refresh: bool,
    pub max_nodes_budget: usize,
}

impl AxTreeState {
    /// Initializes accessibility tree state bounded by `config`.
    pub fn from_config(config: &AxTreeConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            snapshot_epoch: 0,
            active_frame_url: String::new(),
            last_stats: AxCompactionStats::default(),
            stale_needs_refresh: true,
            max_nodes_budget: config.max_nodes,
        })
    }

    /// Commits a compacted accessibility snapshot for `frame_url`.
    pub fn commit_snapshot(&mut self, frame_url: impl Into<String>, stats: AxCompactionStats) {
        self.snapshot_epoch = self.snapshot_epoch.saturating_add(1);
        self.active_frame_url = frame_url.into();
        self.last_stats = stats;
        self.stale_needs_refresh = false;
    }

    /// Marks the cached AX tree stale after a DOM-mutating action (click/type/navigate).
    pub fn invalidate(&mut self) {
        self.stale_needs_refresh = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commit_clears_staleness_and_invalidate_marks_refresh() {
        let mut st = AxTreeState::from_config(&AxTreeConfig::default()).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            assert!(state.stale_needs_refresh);
            state.commit_snapshot("https://example.local", AxCompactionStats::default());
            assert!(!state.stale_needs_refresh);
            assert_eq!(state.snapshot_epoch, 1);
            state.invalidate();
            assert!(state.stale_needs_refresh);
        }
    }
}
