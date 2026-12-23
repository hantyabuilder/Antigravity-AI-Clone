//! Sub-agent lifecycle manager tracking specialist roles, isolation worktrees, and handoffs.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::info;

use crate::error::{AgentOrchestratorError, Result};

/// Specialist persona assigned to an isolated child sub-agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SubAgentRole {
    Architect,
    Coder,
    Reviewer,
    Tester,
    BrowserQa,
}

/// Lifecycle state tracked for every spawned sub-agent instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubAgentStatus {
    Spawned,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl SubAgentStatus {
    /// Returns `true` when this sub-agent currently occupies a concurrency slot.
    #[must_use]
    pub fn is_active(self) -> bool {
        matches!(self, Self::Spawned | Self::Running)
    }
}

/// Runtime descriptor for a spawned specialist sub-agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubAgentRecord {
    pub id: String,
    pub role: SubAgentRole,
    pub task_summary: String,
    pub worktree_branch: String,
    pub status: SubAgentStatus,
    pub outcome_summary: Option<String>,
}

/// Structured handoff payload passed between parent and specialist sub-agents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HandoffMessage {
    pub from_agent: String,
    pub to_agent: String,
    pub summary: String,
    pub artifacts: Vec<String>,
}

/// Coordinates specialist sub-agent spawning, concurrency caps, and handoff logs.
#[derive(Debug, Clone)]
pub struct SubAgentsEngine {
    max_concurrent: usize,
    agents: BTreeMap<String, SubAgentRecord>,
    handoffs: Vec<HandoffMessage>,
    next_seq: u64,
}

impl SubAgentsEngine {
    /// Constructs a new sub-agent coordinator enforcing `max_concurrent` active agents.
    pub fn new(max_concurrent: usize) -> Result<Self> {
        if max_concurrent == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "max_concurrent sub-agents must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            max_concurrent,
            agents: BTreeMap::new(),
            handoffs: Vec::new(),
            next_seq: 1,
        })
    }

    /// Spawns a new isolated sub-agent bound to a dedicated Git worktree branch label.
    pub fn spawn(
        &mut self,
        role: SubAgentRole,
        task_summary: impl Into<String>,
    ) -> Result<SubAgentRecord> {
        let active = self.active_count();
        if active >= self.max_concurrent {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "sub-agent concurrency cap ({}) reached",
                self.max_concurrent
            )));
        }

        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let id = format!("agent-{seq}");
        let record = SubAgentRecord {
            id: id.clone(),
            role,
            task_summary: task_summary.into(),
            worktree_branch: format!("wt/{id}"),
            status: SubAgentStatus::Spawned,
            outcome_summary: None,
        };
        info!(
            target: "agent_orchestrator",
            agent_id = %record.id,
            role = ?record.role,
            branch = %record.worktree_branch,
            "spawned specialist sub-agent"
        );
        self.agents.insert(id, record.clone());
        Ok(record)
    }

    /// Moves a spawned sub-agent into the `Running` state.
    pub fn mark_running(&mut self, agent_id: &str) -> Result<()> {
        let agent = self.agents.get_mut(agent_id).ok_or_else(|| {
            AgentOrchestratorError::NotFound(format!("sub-agent '{agent_id}' not found"))
        })?;
        if agent.status != SubAgentStatus::Spawned {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "sub-agent '{agent_id}' cannot start from {:?}",
                agent.status
            )));
        }
        agent.status = SubAgentStatus::Running;
        Ok(())
    }

    /// Marks an active sub-agent as completed, failed, or cancelled with a summary note.
    pub fn finish(
        &mut self,
        agent_id: &str,
        status: SubAgentStatus,
        summary: impl Into<String>,
    ) -> Result<()> {
        if status.is_active() {
            return Err(AgentOrchestratorError::InvalidState(
                "finish status must be terminal (Completed, Failed, or Cancelled)".to_owned(),
            ));
        }
        let agent = self.agents.get_mut(agent_id).ok_or_else(|| {
            AgentOrchestratorError::NotFound(format!("sub-agent '{agent_id}' not found"))
        })?;
        if !agent.status.is_active() {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "sub-agent '{agent_id}' is already terminal ({:?})",
                agent.status
            )));
        }
        agent.status = status;
        agent.outcome_summary = Some(summary.into());
        Ok(())
    }

    /// Records a structured handoff message between agents.
    pub fn record_handoff(&mut self, msg: HandoffMessage) -> Result<()> {
        if msg.summary.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "handoff summary cannot be empty".to_owned(),
            ));
        }
        self.handoffs.push(msg);
        Ok(())
    }

    /// Returns the number of currently active (`Spawned` or `Running`) sub-agents.
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.agents.values().filter(|a| a.status.is_active()).count()
    }

    /// Retrieves a sub-agent record by ID.
    #[must_use]
    pub fn get(&self, agent_id: &str) -> Option<&SubAgentRecord> {
        self.agents.get(agent_id)
    }

    /// Returns all recorded handoff messages in chronological order.
    #[must_use]
    pub fn handoffs(&self) -> &[HandoffMessage] {
        &self.handoffs
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_concurrency_cap_and_records_handoffs() -> Result<()> {
        let mut engine = SubAgentsEngine::new(2)?;
        let a1 = engine.spawn(SubAgentRole::Architect, "Design API")?;
        let a2 = engine.spawn(SubAgentRole::Coder, "Implement router")?;
        assert!(engine.spawn(SubAgentRole::Tester, "Run tests").is_err());

        engine.mark_running(&a1.id)?;
        engine.finish(&a1.id, SubAgentStatus::Completed, "Spec ready")?;
        engine.record_handoff(HandoffMessage {
            from_agent: a1.id.clone(),
            to_agent: a2.id.clone(),
            summary: "Handing off interface contract".to_owned(),
            artifacts: vec!["plan.md".to_owned()],
        })?;

        let a3 = engine.spawn(SubAgentRole::Reviewer, "Audit diff")?;
        assert_eq!(engine.active_count(), 2);
        assert_eq!(a3.worktree_branch, "wt/agent-3");
        assert_eq!(engine.handoffs().len(), 1);
        Ok(())
    }
}
