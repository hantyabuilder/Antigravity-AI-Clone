//! `petgraph`-backed Task DAG with cycle validation, readiness queries, and DOT export.

use std::collections::{HashMap, VecDeque};
use std::fmt::{self, Write as _};

use petgraph::Direction;
use petgraph::algo::toposort;
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::visit::EdgeRef;
use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};
use crate::planner::planner_engine::SpecialistRole;

/// Strongly-typed identifier for a task inside a [`TaskDag`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct TaskId(String);

impl TaskId {
    /// Wraps a raw string as a task identifier.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Borrows the underlying identifier string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Execution lifecycle state of a single DAG task node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskStatus {
    Pending,
    Running,
    Succeeded,
    Failed,
    Skipped,
}

/// Metadata and mutable scheduling state stored per DAG vertex.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskNode {
    pub id: TaskId,
    pub title: String,
    pub role: SpecialistRole,
    pub prompt: String,
    pub target_paths: Vec<String>,
    pub estimated_tokens: u64,
    pub status: TaskStatus,
    pub attempts: usize,
    pub last_error: Option<String>,
}

impl TaskNode {
    /// Constructs a new pending task node.
    #[must_use]
    pub fn new(
        id: TaskId,
        title: String,
        role: SpecialistRole,
        prompt: String,
        target_paths: Vec<String>,
        estimated_tokens: u64,
    ) -> Self {
        Self {
            id,
            title,
            role,
            prompt,
            target_paths,
            estimated_tokens,
            status: TaskStatus::Pending,
            attempts: 0,
            last_error: None,
        }
    }
}

/// Immutable status snapshot exported for Mission Control UI updates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagNodeSnapshot {
    pub id: TaskId,
    pub title: String,
    pub role: SpecialistRole,
    pub status: TaskStatus,
    pub attempts: usize,
    pub dependencies: Vec<TaskId>,
}

/// Directed acyclic graph describing specialist task dependencies.
#[derive(Debug, Default)]
pub struct TaskDag {
    graph: DiGraph<TaskNode, ()>,
    index_by_id: HashMap<TaskId, NodeIndex>,
}

impl TaskDag {
    /// Creates an empty task DAG.
    #[must_use]
    pub fn new() -> Self {
        Self {
            graph: DiGraph::new(),
            index_by_id: HashMap::new(),
        }
    }

    /// Inserts a task node, rejecting duplicate identifiers.
    pub fn add_task(&mut self, node: TaskNode) -> Result<NodeIndex> {
        if self.index_by_id.contains_key(&node.id) {
            return Err(AgentOrchestratorError::DuplicateTask(node.id.to_string()));
        }
        let id = node.id.clone();
        let idx = self.graph.add_node(node);
        self.index_by_id.insert(id, idx);
        Ok(idx)
    }

    /// Adds a directed edge `prerequisite -> dependent` and rejects immediate cycles.
    pub fn add_dependency(&mut self, prerequisite: &TaskId, dependent: &TaskId) -> Result<()> {
        let from = self
            .index_by_id
            .get(prerequisite)
            .copied()
            .ok_or_else(|| AgentOrchestratorError::NotFound(prerequisite.to_string()))?;
        let to = self
            .index_by_id
            .get(dependent)
            .copied()
            .ok_or_else(|| AgentOrchestratorError::NotFound(dependent.to_string()))?;

        if from == to {
            return Err(AgentOrchestratorError::CyclicDependency(dependent.to_string()));
        }
        if self.graph.find_edge(from, to).is_none() {
            self.graph.add_edge(from, to, ());
        }
        if let Err(cycle) = toposort(&self.graph, None) {
            if let Some(edge) = self.graph.find_edge(from, to) {
                self.graph.remove_edge(edge);
            }
            let offending = self
                .graph
                .node_weight(cycle.node_id())
                .map_or_else(|| dependent.to_string(), |n| n.id.to_string());
            return Err(AgentOrchestratorError::CyclicDependency(offending));
        }
        Ok(())
    }

    /// Validates that the entire graph remains acyclic.
    pub fn validate_acyclic(&self) -> Result<()> {
        toposort(&self.graph, None).map(|_| ()).map_err(|cycle| {
            let offending = self
                .graph
                .node_weight(cycle.node_id())
                .map_or_else(|| "unknown".to_owned(), |n| n.id.to_string());
            AgentOrchestratorError::CyclicDependency(offending)
        })
    }

    /// Returns tasks in a valid topological execution order.
    pub fn topological_order(&self) -> Result<Vec<TaskId>> {
        let order = toposort(&self.graph, None).map_err(|cycle| {
            let offending = self
                .graph
                .node_weight(cycle.node_id())
                .map_or_else(|| "unknown".to_owned(), |n| n.id.to_string());
            AgentOrchestratorError::CyclicDependency(offending)
        })?;
        Ok(order
            .into_iter()
            .filter_map(|idx| self.graph.node_weight(idx).map(|n| n.id.clone()))
            .collect())
    }

    /// Lists all pending tasks whose prerequisites have all succeeded.
    #[must_use]
    pub fn ready_tasks(&self) -> Vec<TaskNode> {
        let mut ready = Vec::new();
        for idx in self.graph.node_indices() {
            let Some(node) = self.graph.node_weight(idx) else {
                continue;
            };
            if node.status != TaskStatus::Pending {
                continue;
            }
            let deps_met = self
                .graph
                .edges_directed(idx, Direction::Incoming)
                .all(|edge| {
                    self.graph
                        .node_weight(edge.source())
                        .is_some_and(|pred| pred.status == TaskStatus::Succeeded)
                });
            if deps_met {
                ready.push(node.clone());
            }
        }
        ready
    }

    /// Marks a task as running and increments its attempt counter.
    pub fn mark_running(&mut self, id: &TaskId) -> Result<()> {
        let idx = self.lookup(id)?;
        let node = self
            .graph
            .node_weight_mut(idx)
            .ok_or_else(|| AgentOrchestratorError::NotFound(id.to_string()))?;
        node.status = TaskStatus::Running;
        node.attempts = node.attempts.saturating_add(1);
        Ok(())
    }

    /// Marks a task as succeeded.
    pub fn mark_succeeded(&mut self, id: &TaskId) -> Result<()> {
        let idx = self.lookup(id)?;
        let node = self
            .graph
            .node_weight_mut(idx)
            .ok_or_else(|| AgentOrchestratorError::NotFound(id.to_string()))?;
        node.status = TaskStatus::Succeeded;
        node.last_error = None;
        Ok(())
    }

    /// Marks a task as failed and skips all transitive downstream dependents.
    pub fn mark_failed_and_skip_dependents(&mut self, id: &TaskId, reason: String) -> Result<Vec<TaskId>> {
        let root_idx = self.lookup(id)?;
        if let Some(node) = self.graph.node_weight_mut(root_idx) {
            node.status = TaskStatus::Failed;
            node.last_error = Some(reason);
        }

        let mut skipped = Vec::new();
        let mut queue = VecDeque::new();
        queue.push_back(root_idx);

        while let Some(current) = queue.pop_front() {
            let children: Vec<NodeIndex> = self
                .graph
                .edges_directed(current, Direction::Outgoing)
                .map(|e| e.target())
                .collect();
            for child in children {
                if let Some(node) = self.graph.node_weight_mut(child) {
                    if node.status == TaskStatus::Pending {
                        node.status = TaskStatus::Skipped;
                        skipped.push(node.id.clone());
                        queue.push_back(child);
                    }
                }
            }
        }
        Ok(skipped)
    }

    /// Returns total task count in this DAG.
    #[must_use]
    pub fn task_count(&self) -> usize {
        self.graph.node_count()
    }

    /// Returns true once no tasks remain `Pending` or `Running`.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.graph
            .node_weights()
            .all(|n| !matches!(n.status, TaskStatus::Pending | TaskStatus::Running))
    }

    /// Exports structured snapshots for UI rendering.
    #[must_use]
    pub fn snapshots(&self) -> Vec<DagNodeSnapshot> {
        self.graph
            .node_indices()
            .filter_map(|idx| {
                let node = self.graph.node_weight(idx)?;
                let dependencies = self
                    .graph
                    .edges_directed(idx, Direction::Incoming)
                    .filter_map(|e| self.graph.node_weight(e.source()).map(|p| p.id.clone()))
                    .collect();
                Some(DagNodeSnapshot {
                    id: node.id.clone(),
                    title: node.title.clone(),
                    role: node.role,
                    status: node.status,
                    attempts: node.attempts,
                    dependencies,
                })
            })
            .collect()
    }

    /// Exports the DAG as Graphviz DOT markup for artifact visualization.
    #[must_use]
    pub fn to_dot(&self) -> String {
        let mut out = String::from("digraph TaskDag {\n  rankdir=LR;\n");
        for node in self.graph.node_weights() {
            let _ = writeln!(
                out,
                "  \"{}\" [label=\"{}\\n({:?})\"];",
                node.id, node.title, node.status
            );
        }
        for edge in self.graph.edge_references() {
            if let (Some(src), Some(dst)) = (
                self.graph.node_weight(edge.source()),
                self.graph.node_weight(edge.target()),
            ) {
                let _ = writeln!(out, "  \"{}\" -> \"{}\";", src.id, dst.id);
            }
        }
        out.push_str("}\n");
        out
    }

    fn lookup(&self, id: &TaskId) -> Result<NodeIndex> {
        self.index_by_id
            .get(id)
            .copied()
            .ok_or_else(|| AgentOrchestratorError::NotFound(id.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_node(id: &str) -> TaskNode {
        TaskNode::new(
            TaskId::new(id),
            id.to_owned(),
            SpecialistRole::Coder,
            "run".to_owned(),
            Vec::new(),
            100,
        )
    }

    #[test]
    fn detects_and_rejects_cycles() -> Result<()> {
        let mut dag = TaskDag::new();
        dag.add_task(sample_node("a"))?;
        dag.add_task(sample_node("b"))?;
        dag.add_dependency(&TaskId::new("a"), &TaskId::new("b"))?;
        assert!(matches!(
            dag.add_dependency(&TaskId::new("b"), &TaskId::new("a")),
            Err(AgentOrchestratorError::CyclicDependency(_))
        ));
        Ok(())
    }

    #[test]
    fn failure_skips_downstream_dependents() -> Result<()> {
        let mut dag = TaskDag::new();
        dag.add_task(sample_node("root"))?;
        dag.add_task(sample_node("mid"))?;
        dag.add_task(sample_node("leaf"))?;
        dag.add_dependency(&TaskId::new("root"), &TaskId::new("mid"))?;
        dag.add_dependency(&TaskId::new("mid"), &TaskId::new("leaf"))?;
        let skipped = dag.mark_failed_and_skip_dependents(&TaskId::new("root"), "compile error".to_owned())?;
        assert_eq!(skipped.len(), 2);
        assert!(dag.is_finished());
        Ok(())
    }
}
