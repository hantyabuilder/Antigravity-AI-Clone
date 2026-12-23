//! Personalized PageRank scoring over cross-language symbol reference graphs.

use std::collections::HashMap;

use petgraph::Direction;
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::visit::EdgeRef;
use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};

/// Hyperparameters controlling PageRank convergence and personalization bias.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PageRankConfig {
    /// Probability of following an outgoing reference edge (typically `0.85`).
    pub damping: f64,
    /// Maximum power-iteration steps before terminating.
    pub max_iterations: usize,
    /// L1 norm delta threshold triggering early convergence.
    pub tolerance: f64,
}

impl Default for PageRankConfig {
    fn default() -> Self {
        Self {
            damping: 0.85,
            max_iterations: 40,
            tolerance: 1e-6,
        }
    }
}

/// Ranked symbol record returned for token-budgeted RepoMap compression.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RankedSymbol {
    pub symbol_id: String,
    pub score: f64,
}

/// Weighted Personalized PageRank engine built on `petgraph`.
#[derive(Debug, Clone)]
pub struct PageRankEngine {
    config: PageRankConfig,
}

impl PageRankEngine {
    /// Validates hyperparameters and constructs a new scorer.
    pub fn new(config: PageRankConfig) -> Result<Self> {
        if !(0.0..1.0).contains(&config.damping) {
            return Err(CodebaseIntelligenceError::InvalidState(
                "damping factor must lie strictly inside (0.0, 1.0)".to_owned(),
            ));
        }
        if config.max_iterations == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "max_iterations must be greater than zero".to_owned(),
            ));
        }
        Ok(Self { config })
    }

    /// Computes Personalized PageRank scores biased toward `seed_weights`.
    pub fn score(
        &self,
        graph: &DiGraph<String, f64>,
        seed_weights: &HashMap<NodeIndex, f64>,
    ) -> Result<Vec<RankedSymbol>> {
        let node_count = graph.node_count();
        if node_count == 0 {
            return Ok(Vec::new());
        }

        let nodes: Vec<NodeIndex> = graph.node_indices().collect();
        let mut index_pos = HashMap::with_capacity(node_count);
        for (pos, &idx) in nodes.iter().enumerate() {
            index_pos.insert(idx, pos);
        }

        let personalization = normalize_personalization(&nodes, seed_weights);
        let mut rank = personalization.clone();
        let mut out_weight_sum = vec![0.0f64; node_count];

        for (pos, &idx) in nodes.iter().enumerate() {
            out_weight_sum[pos] = graph
                .edges_directed(idx, Direction::Outgoing)
                .map(|e| (*e.weight()).max(0.0))
                .sum();
        }

        let mut next_rank = vec![0.0f64; node_count];
        for _iter in 0..self.config.max_iterations {
            let dangling_mass: f64 = nodes
                .iter()
                .enumerate()
                .filter(|(pos, _)| out_weight_sum[*pos] <= f64::EPSILON)
                .map(|(pos, _)| rank[pos])
                .sum();

            for pos in 0..node_count {
                let teleport = (1.0 - self.config.damping) * personalization[pos];
                let dangling = self.config.damping * dangling_mass * personalization[pos];
                next_rank[pos] = teleport + dangling;
            }

            for (src_pos, &src_idx) in nodes.iter().enumerate() {
                let total_out = out_weight_sum[src_pos];
                if total_out <= f64::EPSILON {
                    continue;
                }
                let share = self.config.damping * rank[src_pos] / total_out;
                for edge in graph.edges_directed(src_idx, Direction::Outgoing) {
                    let weight = (*edge.weight()).max(0.0);
                    if let Some(&dst_pos) = index_pos.get(&edge.target()) {
                        next_rank[dst_pos] += share * weight;
                    }
                }
            }

            let delta: f64 = rank
                .iter()
                .zip(next_rank.iter())
                .map(|(old, new)| (new - old).abs())
                .sum();
            std::mem::swap(&mut rank, &mut next_rank);

            if delta <= self.config.tolerance {
                break;
            }
        }

        let mut ranked: Vec<RankedSymbol> = nodes
            .into_iter()
            .enumerate()
            .filter_map(|(pos, idx)| {
                let symbol_id = graph.node_weight(idx)?.clone();
                Some(RankedSymbol {
                    symbol_id,
                    score: rank[pos],
                })
            })
            .collect();

        ranked.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.symbol_id.cmp(&b.symbol_id)));
        Ok(ranked)
    }

    /// Convenience helper returning at most `top_k` highest-ranked symbols.
    pub fn top_k(
        &self,
        graph: &DiGraph<String, f64>,
        seed_weights: &HashMap<NodeIndex, f64>,
        top_k: usize,
    ) -> Result<Vec<RankedSymbol>> {
        let mut ranked = self.score(graph, seed_weights)?;
        ranked.truncate(top_k);
        Ok(ranked)
    }
}

fn normalize_personalization(
    nodes: &[NodeIndex],
    seed_weights: &HashMap<NodeIndex, f64>,
) -> Vec<f64> {
    let mut vec = Vec::with_capacity(nodes.len());
    let mut sum = 0.0f64;

    for idx in nodes {
        let w = seed_weights.get(idx).copied().unwrap_or(0.0).max(0.0);
        vec.push(w);
        sum += w;
    }

    if sum <= f64::EPSILON {
        let uniform = 1.0 / (nodes.len() as f64);
        vec.fill(uniform);
    } else {
        for value in &mut vec {
            *value /= sum;
        }
    }

    vec
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn central_symbol_ranks_highest_and_mass_sums_to_one() -> Result<()> {
        let mut graph = DiGraph::new();
        let core = graph.add_node("editor_core::RopeBuffer".to_owned());
        let a = graph.add_node("editor_core::Cursor".to_owned());
        let b = graph.add_node("gpui_shell::EditorView".to_owned());
        graph.add_edge(a, core, 1.0);
        graph.add_edge(b, core, 2.0);
        graph.add_edge(b, a, 0.5);

        let engine = PageRankEngine::new(PageRankConfig::default())?;
        let ranked = engine.score(&graph, &HashMap::new())?;
        assert_eq!(ranked[0].symbol_id, "editor_core::RopeBuffer");
        let sum: f64 = ranked.iter().map(|r| r.score).sum();
        assert!((sum - 1.0).abs() < 1e-4);
        Ok(())
    }
}
