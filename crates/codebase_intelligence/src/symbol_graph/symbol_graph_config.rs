//! Module `codebase_intelligence::symbol_graph::symbol_graph_config`.
//!
//! Domain responsibility: dependency-graph traversal bounds, edge weights for
//! calls/imports/implementations, and cycle/fan-out caps during symbol lookup.

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};

/// Edge weight multipliers shaping symbol centrality and context neighborhood ranking.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SymbolEdgeWeights {
    pub calls_weight: f32,
    pub imports_weight: f32,
    pub implements_trait_weight: f32,
    pub type_reference_weight: f32,
}

impl Default for SymbolEdgeWeights {
    fn default() -> Self {
        Self {
            calls_weight: 1.5,
            imports_weight: 1.0,
            implements_trait_weight: 2.0,
            type_reference_weight: 1.25,
        }
    }
}

/// Traversal and retention limits protecting symbol-graph queries on large repos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SymbolGraphConfig {
    pub max_hops: usize,
    pub max_neighbors_per_node: usize,
    pub max_total_nodes: usize,
    pub include_private_symbols: bool,
    pub weights: SymbolEdgeWeights,
}

impl Default for SymbolGraphConfig {
    fn default() -> Self {
        Self {
            max_hops: 3,
            max_neighbors_per_node: 64,
            max_total_nodes: 25_000,
            include_private_symbols: true,
            weights: SymbolEdgeWeights::default(),
        }
    }
}

impl SymbolGraphConfig {
    /// Validates positive hop/node limits and finite non-negative edge weights.
    pub fn validate(&self) -> Result<()> {
        if self.max_hops == 0 || self.max_neighbors_per_node == 0 || self.max_total_nodes == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "symbol graph max_hops, max_neighbors_per_node, and max_total_nodes must be > 0"
                    .to_owned(),
            ));
        }
        for w in [
            self.weights.calls_weight,
            self.weights.imports_weight,
            self.weights.implements_trait_weight,
            self.weights.type_reference_weight,
        ] {
            if !w.is_finite() || w < 0.0 {
                return Err(CodebaseIntelligenceError::InvalidState(
                    "symbol graph edge weights must be finite and >= 0".to_owned(),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_symbol_graph_bounds_and_edge_weights() -> Result<()> {
        SymbolGraphConfig::default().validate()?;

        let bad_hops = SymbolGraphConfig {
            max_hops: 0,
            ..SymbolGraphConfig::default()
        };
        assert!(bad_hops.validate().is_err());

        let bad_weight = SymbolGraphConfig {
            weights: SymbolEdgeWeights {
                calls_weight: -0.5,
                ..SymbolEdgeWeights::default()
            },
            ..SymbolGraphConfig::default()
        };
        assert!(bad_weight.validate().is_err());
        Ok(())
    }
}
