//! Cross-language `petgraph` Symbol Graph backing callers, callees, dependency paths, and PageRank.

use std::collections::{HashMap, HashSet, VecDeque};

use petgraph::Direction;
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::visit::EdgeRef;
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{CodebaseIntelligenceError, Result};

/// Broad syntactic category assigned to an extracted symbol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SymbolKind {
    Function,
    Method,
    Struct,
    Enum,
    Trait,
    Module,
    Constant,
}

/// Relationship flavor linking two symbols inside the graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EdgeKind {
    Calls,
    References,
    Imports,
    Implements,
    Defines,
}

/// Canonical vertex payload stored in [`SymbolGraphEngine`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolNode {
    /// Stable qualified symbol identifier (e.g. `editor_core::rope::RopeBuffer`).
    pub id: String,
    /// Display name without module prefix.
    pub name: String,
    /// Workspace-relative file path defining this symbol.
    pub file_path: String,
    /// 1-based starting line number inside `file_path`.
    pub line: usize,
    pub kind: SymbolKind,
}

/// Weighted directed relationship between two symbols.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SymbolEdge {
    pub kind: EdgeKind,
    pub weight: f64,
}

/// Directed cross-file symbol graph with incremental file eviction and path search.
#[derive(Debug, Default)]
pub struct SymbolGraphEngine {
    graph: DiGraph<SymbolNode, SymbolEdge>,
    id_to_index: HashMap<String, NodeIndex>,
    file_to_ids: HashMap<String, HashSet<String>>,
}

impl SymbolGraphEngine {
    /// Creates an empty symbol graph.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts or updates a symbol node and tracks its owning file for incremental eviction.
    pub fn upsert_symbol(&mut self, node: SymbolNode) -> NodeIndex {
        let id = node.id.clone();
        let file = node.file_path.clone();

        if let Some(&existing_idx) = self.id_to_index.get(&id) {
            if let Some(existing) = self.graph.node_weight_mut(existing_idx) {
                let old_file = existing.file_path.clone();
                if old_file != file {
                    if let Some(set) = self.file_to_ids.get_mut(&old_file) {
                        set.remove(&id);
                    }
                    self.file_to_ids
                        .entry(file)
                        .or_default()
                        .insert(id);
                }
                *existing = node;
            }
            return existing_idx;
        }

        let idx = self.graph.add_node(node);
        self.id_to_index.insert(id.clone(), idx);
        self.file_to_ids.entry(file).or_default().insert(id);
        idx
    }

    /// Adds a directed edge between two already-registered symbol IDs.
    pub fn add_edge(
        &mut self,
        from_id: &str,
        to_id: &str,
        kind: EdgeKind,
        weight: f64,
    ) -> Result<()> {
        if weight <= 0.0 || !weight.is_finite() {
            return Err(CodebaseIntelligenceError::InvalidState(
                "symbol edge weight must be finite and greater than zero".to_owned(),
            ));
        }
        let &src = self.id_to_index.get(from_id).ok_or_else(|| {
            CodebaseIntelligenceError::NotFound(format!("source symbol '{from_id}' not found"))
        })?;
        let &dst = self.id_to_index.get(to_id).ok_or_else(|| {
            CodebaseIntelligenceError::NotFound(format!("target symbol '{to_id}' not found"))
        })?;

        self.graph.add_edge(src, dst, SymbolEdge { kind, weight });
        Ok(())
    }

    /// Removes all symbols defined in `file_path`, keeping index maps synchronized after swaps.
    pub fn remove_file(&mut self, file_path: &str) -> usize {
        let Some(ids) = self.file_to_ids.remove(file_path) else {
            return 0;
        };

        let mut removed = 0usize;
        for id in ids {
            let Some(idx) = self.id_to_index.remove(&id) else {
                continue;
            };
            let last_idx = NodeIndex::new(self.graph.node_count().saturating_sub(1));
            self.graph.remove_node(idx);
            removed = removed.saturating_add(1);

            // `petgraph::DiGraph::remove_node` swap-removes the last node into `idx`.
            if idx != last_idx {
                if let Some(moved) = self.graph.node_weight(idx) {
                    self.id_to_index.insert(moved.id.clone(), idx);
                }
            }
        }

        debug!(target: "codebase_intelligence", file = file_path, removed, "evicted file symbols");
        removed
    }

    /// Returns direct outgoing dependencies of `symbol_id`.
    #[must_use]
    pub fn outgoing(&self, symbol_id: &str) -> Vec<(&SymbolNode, SymbolEdge)> {
        let Some(&idx) = self.id_to_index.get(symbol_id) else {
            return Vec::new();
        };
        self.graph
            .edges_directed(idx, Direction::Outgoing)
            .filter_map(|edge| Some((self.graph.node_weight(edge.target())?, *edge.weight())))
            .collect()
    }

    /// Returns direct incoming dependents (callers/referencers) of `symbol_id`.
    #[must_use]
    pub fn incoming(&self, symbol_id: &str) -> Vec<(&SymbolNode, SymbolEdge)> {
        let Some(&idx) = self.id_to_index.get(symbol_id) else {
            return Vec::new();
        };
        self.graph
            .edges_directed(idx, Direction::Incoming)
            .filter_map(|edge| Some((self.graph.node_weight(edge.source())?, *edge.weight())))
            .collect()
    }

    /// Finds the shortest directed symbol path from `from_id` to `to_id` using BFS.
    #[must_use]
    pub fn shortest_path(&self, from_id: &str, to_id: &str) -> Option<Vec<String>> {
        let &start = self.id_to_index.get(from_id)?;
        let &goal = self.id_to_index.get(to_id)?;
        if start == goal {
            return Some(vec![from_id.to_owned()]);
        }

        let mut queue = VecDeque::from([start]);
        let mut parent: HashMap<NodeIndex, NodeIndex> = HashMap::new();
        let mut visited: HashSet<NodeIndex> = HashSet::from([start]);

        while let Some(current) = queue.pop_front() {
            for edge in self.graph.edges_directed(current, Direction::Outgoing) {
                let next = edge.target();
                if !visited.insert(next) {
                    continue;
                }
                parent.insert(next, current);
                if next == goal {
                    let mut path = vec![self.graph.node_weight(goal)?.id.clone()];
                    let mut cursor = goal;
                    while let Some(&prev) = parent.get(&cursor) {
                        path.push(self.graph.node_weight(prev)?.id.clone());
                        cursor = prev;
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push_back(next);
            }
        }
        None
    }

    /// Materializes a simplified weighted graph directly consumable by [`crate::pagerank::pagerank_engine::PageRankEngine`].
    #[must_use]
    pub fn to_pagerank_graph(&self) -> (DiGraph<String, f64>, HashMap<String, NodeIndex>) {
        let mut out = DiGraph::with_capacity(self.graph.node_count(), self.graph.edge_count());
        let mut index_map = HashMap::with_capacity(self.graph.node_count());
        let mut remap = HashMap::with_capacity(self.graph.node_count());

        for idx in self.graph.node_indices() {
            if let Some(node) = self.graph.node_weight(idx) {
                let new_idx = out.add_node(node.id.clone());
                index_map.insert(node.id.clone(), new_idx);
                remap.insert(idx, new_idx);
            }
        }

        for edge in self.graph.edge_references() {
            if let (Some(&src), Some(&dst)) = (remap.get(&edge.source()), remap.get(&edge.target()))
            {
                out.add_edge(src, dst, edge.weight().weight);
            }
        }

        (out, index_map)
    }

    /// Total symbol vertex count.
    #[must_use]
    pub fn symbol_count(&self) -> usize {
        self.graph.node_count()
    }

    /// Total directed edge count.
    #[must_use]
    pub fn edge_count(&self) -> usize {
        self.graph.edge_count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pagerank::pagerank_engine::{PageRankConfig, PageRankEngine};

    fn make_symbol(id: &str, name: &str, file: &str, line: usize) -> SymbolNode {
        SymbolNode {
            id: id.to_owned(),
            name: name.to_owned(),
            file_path: file.to_owned(),
            line,
            kind: SymbolKind::Function,
        }
    }

    #[test]
    fn tracks_paths_pagerank_export_and_file_eviction() -> Result<()> {
        let mut graph = SymbolGraphEngine::new();
        graph.upsert_symbol(make_symbol("app::main", "main", "src/main.rs", 1));
        graph.upsert_symbol(make_symbol("router::dispatch", "dispatch", "src/router.rs", 10));
        graph.upsert_symbol(make_symbol("llm::complete", "complete", "src/llm.rs", 25));

        graph.add_edge("app::main", "router::dispatch", EdgeKind::Calls, 1.0)?;
        graph.add_edge("router::dispatch", "llm::complete", EdgeKind::Calls, 2.0)?;

        assert_eq!(
            graph.shortest_path("app::main", "llm::complete"),
            Some(vec![
                "app::main".to_owned(),
                "router::dispatch".to_owned(),
                "llm::complete".to_owned()
            ])
        );

        let (pr_graph, _indices) = graph.to_pagerank_graph();
        let ranked = PageRankEngine::new(PageRankConfig::default())?
            .score(&pr_graph, &HashMap::new())?;
        assert_eq!(ranked[0].symbol_id, "llm::complete");

        let removed = graph.remove_file("src/router.rs");
        assert_eq!(removed, 1);
        assert_eq!(graph.symbol_count(), 2);
        assert_eq!(graph.shortest_path("app::main", "llm::complete"), None);
        Ok(())
    }
}
