//! Module `codebase_intelligence::symbol_graph::symbol_graph_state`.
//!
//! Domain responsibility: workspace symbol-graph indexing phase, node/edge tallies,
//! incremental dirty-file queue, and last rebuild epoch tracking.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::codebase_intelligence_marker;
use crate::error::Result;
use crate::symbol_graph::symbol_graph_config::SymbolGraphConfig;

/// Indexing lifecycle phase of the workspace call/import symbol graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SymbolGraphPhase {
    #[default]
    Empty,
    IndexingInitial,
    Ready,
    UpdatingIncremental,
}

/// Live state snapshot of [`crate::symbol_graph::symbol_graph_engine::SymbolGraphEngine`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolGraphState {
    pub phase: SymbolGraphPhase,
    pub node_count: usize,
    pub edge_count: usize,
    pub dirty_files: BTreeSet<String>,
    pub graph_epoch: u64,
    pub max_nodes: usize,
}

impl SymbolGraphState {
    /// Initializes graph tracking state validated against `config`.
    pub fn from_config(config: &SymbolGraphConfig) -> Result<Self> {
        let _ = codebase_intelligence_marker();
        config.validate()?;
        Ok(Self {
            phase: SymbolGraphPhase::Empty,
            node_count: 0,
            edge_count: 0,
            dirty_files: BTreeSet::new(),
            graph_epoch: 0,
            max_nodes: config.max_nodes_per_workspace,
        })
    }

    /// Marks `file_path` as needing incremental AST symbol re-extraction.
    pub fn mark_file_dirty(&mut self, file_path: impl Into<String>) {
        self.dirty_files.insert(file_path.into());
        if self.phase == SymbolGraphPhase::Ready {
            self.phase = SymbolGraphPhase::UpdatingIncremental;
        }
    }

    /// Commits graph totals after a full or incremental update completes.
    pub fn commit_update(&mut self, node_count: usize, edge_count: usize) {
        self.node_count = node_count;
        self.edge_count = edge_count;
        self.dirty_files.clear();
        self.graph_epoch = self.graph_epoch.saturating_add(1);
        self.phase = if node_count == 0 {
            SymbolGraphPhase::Empty
        } else {
            SymbolGraphPhase::Ready
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incremental_dirty_marking_and_commit_advance_epoch() {
        let mut st = SymbolGraphState::from_config(&SymbolGraphConfig::default()).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            state.commit_update(120, 340);
            assert_eq!(state.phase, SymbolGraphPhase::Ready);
            assert_eq!(state.graph_epoch, 1);
            state.mark_file_dirty("src/main.rs");
            assert_eq!(state.phase, SymbolGraphPhase::UpdatingIncremental);
            state.commit_update(125, 355);
            assert!(state.dirty_files.is_empty());
            assert_eq!(state.graph_epoch, 2);
        }
    }
}
