//! Module `gpui_shell::mission_control::mission_control_engine`.
//!
//! Domain responsibility: coordinates live [`MissionControlState`] transitions,
//! specialist agent lane allocations, token/cost accumulation, filtered UI
//! render snapshots, and bounded timeline feeds for the Mission Control view.

use std::collections::BTreeMap;

use agent_orchestrator::{DagNodeSnapshot, TaskStatus};
use tracing::debug;

use crate::error::{GpuiShellError, Result};

use super::mission_control_state::{
    ApprovalRequest, ArtifactComment, MissionControlState, MissionPhase,
};
use super::mission_control_types::{
    AgentLaneStatus, MissionCostBreakdown, MissionFilter, MissionTimelineEvent,
    MissionTimelineKind, MissionUiSnapshot,
};

/// Bounded coordinator orchestrating Mission Control state, lanes, and UI snapshots.
#[derive(Debug, Clone)]
pub struct MissionControlEngine {
    state: MissionControlState,
    lanes: BTreeMap<String, AgentLaneStatus>,
    timeline: Vec<MissionTimelineEvent>,
    max_timeline_events: usize,
    next_event_id: u64,
    cost: MissionCostBreakdown,
}

impl MissionControlEngine {
    /// Creates a new Mission Control engine with a validated timeline buffer capacity.
    pub fn new(
        mission_id: impl Into<String>,
        goal: impl Into<String>,
        max_timeline_events: usize,
    ) -> Result<Self> {
        let mission_id_str = mission_id.into();
        let goal_str = goal.into();
        if mission_id_str.trim().is_empty() || goal_str.trim().is_empty() {
            return Err(GpuiShellError::InvalidState(
                "mission_id and goal cannot be empty".to_owned(),
            ));
        }
        if max_timeline_events == 0 {
            return Err(GpuiShellError::InvalidState(
                "max_timeline_events must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            state: MissionControlState::new(mission_id_str, goal_str),
            lanes: BTreeMap::new(),
            timeline: Vec::new(),
            max_timeline_events,
            next_event_id: 1,
            cost: MissionCostBreakdown::default(),
        })
    }

    /// Borrows the underlying reactive Mission Control state.
    #[must_use]
    pub const fn state(&self) -> &MissionControlState {
        &self.state
    }

    /// Returns the cumulative cost and prompt-cache breakdown.
    #[must_use]
    pub const fn cost_breakdown(&self) -> MissionCostBreakdown {
        self.cost
    }

    /// Synchronizes DAG task snapshots from `agent_orchestrator` and records a timeline marker.
    pub fn apply_dag_snapshots(&mut self, snapshots: Vec<DagNodeSnapshot>, timestamp_ms: u64) {
        let prev_phase = self.state.phase;
        let count = snapshots.len();
        self.state.sync_dag_snapshots(snapshots);
        let kind = match self.state.phase {
            MissionPhase::Completed => MissionTimelineKind::VerificationPassed,
            MissionPhase::Failed => MissionTimelineKind::VerificationFailed,
            MissionPhase::Planning => MissionTimelineKind::PlanGenerated,
            _ => MissionTimelineKind::TaskDispatched,
        };
        if prev_phase != self.state.phase || count > 0 {
            self.push_timeline_event(
                timestamp_ms,
                kind,
                None,
                "orchestrator",
                format!("Synced {count} DAG task(s); phase={:?}", self.state.phase),
            );
        }
    }

    /// Registers or updates a specialist sub-agent execution lane.
    pub fn update_lane(&mut self, lane: AgentLaneStatus) -> Result<()> {
        if lane.agent_id.trim().is_empty() || lane.role.trim().is_empty() {
            return Err(GpuiShellError::InvalidState(
                "agent lane id and role cannot be empty".to_owned(),
            ));
        }
        self.lanes.insert(lane.agent_id.clone(), lane);
        Ok(())
    }

    /// Enqueues a sandbox/tool human approval request and logs a timeline entry.
    pub fn request_approval(&mut self, approval: ApprovalRequest, timestamp_ms: u64) -> Result<()> {
        if approval.request_id.trim().is_empty() || approval.summary.trim().is_empty() {
            return Err(GpuiShellError::InvalidState(
                "approval request_id and summary cannot be empty".to_owned(),
            ));
        }
        let task_id = approval.task_id.clone();
        let summary = approval.summary.clone();
        self.state.enqueue_approval(approval);
        self.push_timeline_event(
            timestamp_ms,
            MissionTimelineKind::ApprovalRequested,
            Some(task_id),
            "security_sandbox",
            summary,
        );
        Ok(())
    }

    /// Resolves an outstanding approval request and records the decision in the feed.
    pub fn resolve_approval(
        &mut self,
        request_id: &str,
        approved: bool,
        reviewer: &str,
        timestamp_ms: u64,
    ) -> Result<ApprovalRequest> {
        let removed = self.state.resolve_approval(request_id)?;
        let verdict = if approved { "approved" } else { "denied" };
        self.push_timeline_event(
            timestamp_ms,
            MissionTimelineKind::ApprovalResolved,
            Some(removed.task_id.clone()),
            reviewer,
            format!("Request '{request_id}' {verdict}"),
        );
        Ok(removed)
    }

    /// Adds a line-pinned review comment to an artifact.
    pub fn add_comment(&mut self, comment: ArtifactComment, timestamp_ms: u64) -> Result<()> {
        let path = comment.artifact_path.clone();
        let author = comment.author.clone();
        self.state.add_comment(comment)?;
        self.push_timeline_event(
            timestamp_ms,
            MissionTimelineKind::ArtifactUpdated,
            None,
            author,
            format!("Added inline comment on {path}"),
        );
        Ok(())
    }

    /// Resolves an existing artifact review comment.
    pub fn resolve_comment(&mut self, comment_id: &str) -> Result<()> {
        self.state.resolve_comment(comment_id)
    }

    /// Accumulates token usage and cache hit telemetry into both cost metrics and state.
    pub fn record_token_usage(
        &mut self,
        input_tokens: u64,
        output_tokens: u64,
        cached_tokens: u64,
        estimated_usd_cents: u64,
    ) {
        self.cost.input_tokens = self.cost.input_tokens.saturating_add(input_tokens);
        self.cost.output_tokens = self.cost.output_tokens.saturating_add(output_tokens);
        self.cost.cached_tokens = self.cost.cached_tokens.saturating_add(cached_tokens);
        self.cost.estimated_usd_cents = self
            .cost
            .estimated_usd_cents
            .saturating_add(estimated_usd_cents);
        self.state
            .record_tokens(input_tokens.saturating_add(output_tokens));
    }

    /// Returns filtered task snapshots sorted deterministically by task ID.
    #[must_use]
    pub fn filtered_tasks(&self, filter: &MissionFilter) -> Vec<&DagNodeSnapshot> {
        self.state
            .tasks
            .values()
            .filter(|task| filter.matches_query(&task.title) || filter.matches_query(task.id.as_str()))
            .filter(|task| {
                if let Some(phase) = filter.phase_filter {
                    match phase {
                        MissionPhase::Completed => task.status == TaskStatus::Succeeded,
                        MissionPhase::Executing => task.status == TaskStatus::Running,
                        MissionPhase::Failed => task.status == TaskStatus::Failed,
                        MissionPhase::Planning | MissionPhase::Idle => {
                            task.status == TaskStatus::Pending
                        }
                        MissionPhase::AwaitingApproval => !self.state.pending_approvals.is_empty(),
                    }
                } else {
                    true
                }
            })
            .collect()
    }

    /// Emits a validated UI snapshot suitable for GPUI frame rendering.
    pub fn build_snapshot(&self, filter: &MissionFilter) -> Result<MissionUiSnapshot> {
        let mut snapshot = MissionUiSnapshot {
            mission_id: self.state.mission_id.clone(),
            phase: self.state.phase,
            progress: self.state.progress(),
            lanes: self.lanes.values().cloned().collect(),
            recent_events: Vec::new(),
            cost: self.cost,
        };
        for event in &self.timeline {
            if filter.matches_query(&event.summary) || filter.matches_query(&event.actor) {
                snapshot.push_event(event.clone(), self.max_timeline_events);
            }
        }
        snapshot.validate()?;
        debug!(
            target: "gpui_shell",
            mission_id = %snapshot.mission_id,
            events = snapshot.recent_events.len(),
            "built MissionUiSnapshot"
        );
        Ok(snapshot)
    }

    fn push_timeline_event(
        &mut self,
        timestamp_ms: u64,
        kind: MissionTimelineKind,
        task_id: Option<String>,
        actor: impl Into<String>,
        summary: impl Into<String>,
    ) {
        let event_id = self.next_event_id;
        self.next_event_id = self.next_event_id.saturating_add(1);
        self.timeline.push(MissionTimelineEvent {
            event_id,
            timestamp_ms,
            kind,
            task_id,
            actor: actor.into(),
            summary: summary.into(),
        });
        if self.timeline.len() > self.max_timeline_events {
            let excess = self.timeline.len() - self.max_timeline_events;
            self.timeline.drain(..excess);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_orchestrator::{SpecialistRole, TaskId};

    #[test]
    fn manages_mission_lifecycle_lanes_and_snapshots() -> Result<()> {
        let mut engine = MissionControlEngine::new("m-55", "Build GPUI shell", 4)?;
        engine.update_lane(AgentLaneStatus {
            agent_id: "coder-lane-1".to_owned(),
            role: "coder".to_owned(),
            active_task_id: Some("t1".to_owned()),
            model_id: "claude-4.5".to_owned(),
            tokens_used: 1200,
            idle: false,
        })?;

        engine.apply_dag_snapshots(
            vec![DagNodeSnapshot {
                id: TaskId::new("t1"),
                title: "Implement shader uniforms".to_owned(),
                role: SpecialistRole::Coder,
                status: TaskStatus::Running,
                attempts: 1,
                dependencies: Vec::new(),
            }],
            100,
        );
        engine.record_token_usage(1000, 400, 600, 5);
        assert_eq!(engine.cost_breakdown().total_tokens(), 1400);

        engine.request_approval(
            ApprovalRequest {
                request_id: "req-1".to_owned(),
                task_id: "t1".to_owned(),
                summary: "Run cargo test".to_owned(),
                command_preview: Some("cargo test".to_owned()),
            },
            200,
        )?;
        assert_eq!(engine.state().phase, MissionPhase::AwaitingApproval);

        engine.resolve_approval("req-1", true, "developer", 300)?;
        assert_eq!(engine.state().phase, MissionPhase::Executing);

        let filter = MissionFilter::default();
        assert_eq!(engine.filtered_tasks(&filter).len(), 1);
        let snapshot = engine.build_snapshot(&filter)?;
        assert_eq!(snapshot.recent_events.len(), 3);
        assert_eq!(snapshot.lanes.len(), 1);
        Ok(())
    }

    #[test]
    fn rejects_invalid_engine_bounds() {
        assert!(MissionControlEngine::new("", "goal", 10).is_err());
        assert!(MissionControlEngine::new("m-1", "goal", 0).is_err());
    }
}
