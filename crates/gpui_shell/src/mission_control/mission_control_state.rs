//! Reactive state store backing the Agent Mission Control dashboard.

use std::collections::BTreeMap;

use agent_orchestrator::{DagNodeSnapshot, TaskStatus};
use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};

/// High-level mission lifecycle state shown in the Mission Control header.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MissionPhase {
    Idle,
    Planning,
    Executing,
    AwaitingApproval,
    Completed,
    Failed,
}

/// Interactive review comment pinned to an artifact line or plan step.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactComment {
    pub comment_id: String,
    pub artifact_path: String,
    pub line_number: usize,
    pub author: String,
    pub body: String,
    pub resolved: bool,
}

/// Pending human-in-the-loop approval request surfaced by sandbox or planner policies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalRequest {
    pub request_id: String,
    pub task_id: String,
    pub summary: String,
    pub command_preview: Option<String>,
}

/// Immutable telemetry counters derived from the active mission state.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct MissionProgress {
    pub total_tasks: usize,
    pub completed_tasks: usize,
    pub running_tasks: usize,
    pub failed_tasks: usize,
    pub unresolved_comments: usize,
}

/// Central Mission Control dashboard state synchronized across agent events.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MissionControlState {
    pub mission_id: String,
    pub goal: String,
    pub phase: MissionPhase,
    pub tasks: BTreeMap<String, DagNodeSnapshot>,
    pub comments: Vec<ArtifactComment>,
    pub pending_approvals: Vec<ApprovalRequest>,
    pub tokens_consumed: u64,
}

impl MissionControlState {
    /// Creates a new idle Mission Control state for a workspace session.
    #[must_use]
    pub fn new(mission_id: impl Into<String>, goal: impl Into<String>) -> Self {
        Self {
            mission_id: mission_id.into(),
            goal: goal.into(),
            phase: MissionPhase::Idle,
            tasks: BTreeMap::new(),
            comments: Vec::new(),
            pending_approvals: Vec::new(),
            tokens_consumed: 0,
        }
    }

    /// Synchronizes DAG task snapshots emitted by `agent_orchestrator`.
    pub fn sync_dag_snapshots(&mut self, snapshots: Vec<DagNodeSnapshot>) {
        self.tasks.clear();
        for snap in snapshots {
            self.tasks.insert(snap.id.to_string(), snap);
        }
        self.recompute_phase();
    }

    /// Adds a pending approval request and pauses the mission phase until resolved.
    pub fn enqueue_approval(&mut self, approval: ApprovalRequest) {
        self.pending_approvals.push(approval);
        self.phase = MissionPhase::AwaitingApproval;
    }

    /// Resolves and removes an approval request by ID.
    pub fn resolve_approval(&mut self, request_id: &str) -> Result<ApprovalRequest> {
        let pos = self
            .pending_approvals
            .iter()
            .position(|a| a.request_id == request_id)
            .ok_or_else(|| GpuiShellError::NotFound(format!("approval '{request_id}' not found")))?;
        let removed = self.pending_approvals.remove(pos);
        self.recompute_phase();
        Ok(removed)
    }

    /// Appends an anchored inline review comment to an artifact.
    pub fn add_comment(&mut self, comment: ArtifactComment) -> Result<()> {
        if comment.body.trim().is_empty() {
            return Err(GpuiShellError::InvalidState(
                "artifact comment body cannot be empty".to_owned(),
            ));
        }
        self.comments.push(comment);
        Ok(())
    }

    /// Marks an existing artifact comment as resolved.
    pub fn resolve_comment(&mut self, comment_id: &str) -> Result<()> {
        let comment = self
            .comments
            .iter_mut()
            .find(|c| c.comment_id == comment_id)
            .ok_or_else(|| GpuiShellError::NotFound(format!("comment '{comment_id}' not found")))?;
        comment.resolved = true;
        Ok(())
    }

    /// Records incremental token usage reported by `llm_router`.
    pub fn record_tokens(&mut self, tokens: u64) {
        self.tokens_consumed = self.tokens_consumed.saturating_add(tokens);
    }

    /// Computes live task progress counters for UI rendering.
    #[must_use]
    pub fn progress(&self) -> MissionProgress {
        let mut stats = MissionProgress {
            total_tasks: self.tasks.len(),
            unresolved_comments: self.comments.iter().filter(|c| !c.resolved).count(),
            ..MissionProgress::default()
        };
        for task in self.tasks.values() {
            match task.status {
                TaskStatus::Succeeded => stats.completed_tasks += 1,
                TaskStatus::Running => stats.running_tasks += 1,
                TaskStatus::Failed => stats.failed_tasks += 1,
                TaskStatus::Pending | TaskStatus::Skipped => {}
            }
        }
        stats
    }

    fn recompute_phase(&mut self) {
        if !self.pending_approvals.is_empty() {
            self.phase = MissionPhase::AwaitingApproval;
            return;
        }
        if self.tasks.is_empty() {
            self.phase = MissionPhase::Idle;
            return;
        }
        let prog = self.progress();
        if prog.failed_tasks > 0 {
            self.phase = MissionPhase::Failed;
        } else if prog.completed_tasks == prog.total_tasks {
            self.phase = MissionPhase::Completed;
        } else if prog.running_tasks > 0 || prog.completed_tasks > 0 {
            self.phase = MissionPhase::Executing;
        } else {
            self.phase = MissionPhase::Planning;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_orchestrator::{SpecialistRole, TaskId};

    #[test]
    fn tracks_approvals_comments_and_phase_transitions() -> Result<()> {
        let mut state = MissionControlState::new("m-1", "Implement RopeBuffer");
        state.sync_dag_snapshots(vec![DagNodeSnapshot {
            id: TaskId::new("coder-0"),
            title: "Write buffer.rs".to_owned(),
            role: SpecialistRole::Coder,
            status: TaskStatus::Running,
            attempts: 1,
            dependencies: Vec::new(),
        }]);
        assert_eq!(state.phase, MissionPhase::Executing);

        state.enqueue_approval(ApprovalRequest {
            request_id: "appr-1".to_owned(),
            task_id: "coder-0".to_owned(),
            summary: "Run cargo test".to_owned(),
            command_preview: Some("cargo test -p editor_core".to_owned()),
        });
        assert_eq!(state.phase, MissionPhase::AwaitingApproval);

        state.resolve_approval("appr-1")?;
        assert_eq!(state.phase, MissionPhase::Executing);

        state.add_comment(ArtifactComment {
            comment_id: "c-1".to_owned(),
            artifact_path: "plan.md".to_owned(),
            line_number: 12,
            author: "reviewer".to_owned(),
            body: "Check UTF-8 boundary".to_owned(),
            resolved: false,
        })?;
        assert_eq!(state.progress().unresolved_comments, 1);
        state.resolve_comment("c-1")?;
        assert_eq!(state.progress().unresolved_comments, 0);
        Ok(())
    }
}
