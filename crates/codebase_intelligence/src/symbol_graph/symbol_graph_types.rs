//! Module `codebase_intelligence::symbol_graph::symbol_graph_types`.
//!
//! Domain responsibility: visibility levels, validated source spans, graph
//! traversal filters, PageRank centrality rankings, and blast-radius impact
//! slices over [`SymbolGraphEngine`].

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};

use super::symbol_graph_engine::EdgeKind;

/// Visibility scope attached to an extracted symbol definition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SymbolVisibility {
    Public,
    Crate,
    Module,
    Private,
}

/// 1-based line and 0-based column source span for a symbol definition or reference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolRange {
    pub start_line: usize,
    pub start_col: u32,
    pub end_line: usize,
    pub end_col: u32,
}

impl SymbolRange {
    /// Constructs a validated non-inverted source range.
    pub fn new(
        start_line: usize,
        start_col: u32,
        end_line: usize,
        end_col: u32,
    ) -> Result<Self> {
        if start_line == 0 || end_line == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "symbol range lines are 1-based and must be >= 1".to_owned(),
            ));
        }
        if end_line < start_line || (end_line == start_line && end_col < start_col) {
            return Err(CodebaseIntelligenceError::InvalidState(
                "symbol range end precedes start".to_owned(),
            ));
        }
        Ok(Self {
            start_line,
            start_col,
            end_line,
            end_col,
        })
    }

    /// Number of lines spanned by this symbol definition.
    #[must_use]
    pub const fn line_span(&self) -> usize {
        self.end_line.saturating_sub(self.start_line).saturating_add(1)
    }
}

/// Rich signature metadata rendered into RepoMap and context packs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolSignature {
    pub qualified_name: String,
    pub display_signature: String,
    pub doc_summary: Option<String>,
    pub visibility: SymbolVisibility,
    pub is_async: bool,
    pub is_generic: bool,
}

/// Traversal direction applied during caller/callee or blast-radius queries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraversalDirection {
    Callers,
    #[default]
    Callees,
    Both,
}

/// Bounded filter constraining BFS/DFS graph neighborhood extraction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GraphWalkFilter {
    pub direction: TraversalDirection,
    pub max_depth: usize,
    pub max_nodes: usize,
    pub allowed_edge_kinds: Vec<EdgeKind>,
    pub min_edge_weight: f64,
    pub include_tests: bool,
}

impl Default for GraphWalkFilter {
    fn default() -> Self {
        Self {
            direction: TraversalDirection::Both,
            max_depth: 3,
            max_nodes: 128,
            allowed_edge_kinds: Vec::new(),
            min_edge_weight: 0.0,
            include_tests: false,
        }
    }
}

impl GraphWalkFilter {
    /// Validates finite weights and positive node/depth caps.
    pub fn validate(&self) -> Result<()> {
        if self.max_depth == 0 || self.max_nodes == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "graph walk max_depth and max_nodes must be greater than zero".to_owned(),
            ));
        }
        if !self.min_edge_weight.is_finite() || self.min_edge_weight < 0.0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "graph walk min_edge_weight must be finite and non-negative".to_owned(),
            ));
        }
        Ok(())
    }

    /// Evaluates whether an edge kind and weight pass this filter.
    #[must_use]
    pub fn permits_edge(&self, kind: EdgeKind, weight: f64) -> bool {
        if !weight.is_finite() || weight < self.min_edge_weight {
            return false;
        }
        if self.allowed_edge_kinds.is_empty() {
            return true;
        }
        self.allowed_edge_kinds.contains(&kind)
    }
}

/// Computed graph centrality summary used to prioritize symbols in prompts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CentralityRanking {
    pub symbol_id: String,
    pub in_degree: usize,
    pub out_degree: usize,
    pub pagerank_score: f64,
    pub blast_radius_files: usize,
}

/// Impact slice produced when analyzing edits to a target symbol.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ImpactSlice {
    pub root_symbol_id: String,
    pub affected_files: Vec<String>,
    pub reachable_symbols: Vec<String>,
    pub truncated: bool,
}

/// Aggregate graph health and connectivity metrics for diagnostics.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GraphHealthStats {
    pub total_nodes: usize,
    pub total_edges: usize,
    pub orphan_nodes: usize,
    pub dense_hubs: usize,
    pub average_out_degree: f64,
}

impl GraphHealthStats {
    /// Computes average out-degree safely without dividing by zero.
    #[must_use]
    pub fn from_counts(
        total_nodes: usize,
        total_edges: usize,
        orphan_nodes: usize,
        dense_hubs: usize,
    ) -> Self {
        let average_out_degree = if total_nodes == 0 {
            0.0
        } else {
            (total_edges as f64) / (total_nodes as f64)
        };
        Self {
            total_nodes,
            total_edges,
            orphan_nodes,
            dense_hubs,
            average_out_degree,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_symbol_range_and_walk_filter() -> Result<()> {
        let range = SymbolRange::new(10, 4, 24, 1)?;
        assert_eq!(range.line_span(), 15);
        assert!(SymbolRange::new(0, 0, 1, 0).is_err());
        assert!(SymbolRange::new(12, 0, 10, 5).is_err());

        let filter = GraphWalkFilter {
            allowed_edge_kinds: vec![EdgeKind::Calls, EdgeKind::Implements],
            min_edge_weight: 0.5,
            ..GraphWalkFilter::default()
        };
        filter.validate()?;
        assert!(filter.permits_edge(EdgeKind::Calls, 0.8));
        assert!(!filter.permits_edge(EdgeKind::Imports, 1.0));
        assert!(!filter.permits_edge(EdgeKind::Calls, 0.2));
        Ok(())
    }

    #[test]
    fn health_stats_handles_empty_graph() {
        let stats = GraphHealthStats::from_counts(0, 0, 0, 0);
        assert!((stats.average_out_degree - 0.0).abs() < f64::EPSILON);
        let populated = GraphHealthStats::from_counts(10, 25, 1, 2);
        assert!((populated.average_out_degree - 2.5).abs() < f64::EPSILON);
    }
}
