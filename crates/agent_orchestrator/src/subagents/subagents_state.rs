//! Module `agent_orchestrator::subagents::subagents_state`.
//!
//! Domain responsibility: active sub-agent pool state, per-role concurrency counts,
//! active Git worktree lease tally, and spawn-budget enforcement.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};
use crate::subagents::subagents_config::SubAgentsConfig;
use crate::subagents::subagents_engine::{SubAgentRole, SubAgentStatus};

/// Lightweight live record for an active specialist sub-agent instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveSubAgentEntry {
    pub agent_id: String,
    pub role: SubAgentRole,
    pub status: SubAgentStatus,
    pub worktree_path: Option<String>,
}

/// Fleet-wide runtime occupancy and lifecycle summary for spawned sub-agents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubAgentsState {
    pub max_concurrent: usize,
    pub active: BTreeMap<String, ActiveSubAgentEntry>,
    pub completed_total: u64,
    pub failed_total: u64,
}

impl SubAgentsState {
    /// Initializes sub-agent fleet state bound by `config.max_concurrent_subagents`.
    pub fn from_config(config: &SubAgentsConfig) -> Result<Self> {
        if config.max_concurrent_subagents == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "max_concurrent_subagents must be >= 1".to_owned(),
            ));
        }

        Ok(Self {
            max_concurrent: config.max_concurrent_subagents,
            active: BTreeMap::new(),
            completed_total: 0,
            failed_total: 0,
        })
    }

    /// Registers a newly spawned sub-agent if fleet capacity permits.
    pub fn register_spawn(&mut self, entry: ActiveSubAgentEntry) -> Result<()> {
        if self.active.len() >= self.max_concurrent {
            return Err(AgentOrchestratorError::InvalidState(
                "sub-agent concurrency cap reached".to_owned(),
            ));
        }
        if entry.agent_id.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "sub-agent id must not be empty".to_owned(),
            ));
        }
        self.active.insert(entry.agent_id.clone(), entry);
        Ok(())
    }

    /// Finalizes an active sub-agent and updates lifetime completion/failure tallies.
    pub fn finish_agent(&mut self, agent_id: &str, terminal_status: SubAgentStatus) -> Result<ActiveSubAgentEntry> {
        let mut entry = self.active.remove(agent_id).ok_or_else(|| {
            AgentOrchestratorError::NotFound(format!("sub-agent '{agent_id}' not active"))
        })?;
        entry.status = terminal_status;
        match terminal_status {
            SubAgentStatus::Completed => self.completed_total = self.completed_total.saturating_add(1),
            SubAgentStatus::Failed | SubAgentStatus::Cancelled => {
                self.failed_total = self.failed_total.saturating_add(1);
            }
            SubAgentStatus::Spawned | SubAgentStatus::Running => {}
        }
        Ok(entry)
    }

    /// Counts currently active agents fulfilling `role`.
    #[must_use]
    pub fn count_by_role(&self, role: SubAgentRole) -> usize {
        self.active.values().filter(|a| a.role == role).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_capacity_and_tracks_completion_counters() {
        let mut cfg = SubAgentsConfig::default();
        cfg.max_concurrent_subagents = 2;
        let mut st = SubAgentsState::from_config(&cfg).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            assert!(
                state
                    .register_spawn(ActiveSubAgentEntry {
                        agent_id: "coder-1".to_owned(),
                        role: SubAgentRole::Coder,
                        status: SubAgentStatus::Running,
                        worktree_path: None,
                    })
                    .is_ok()
            );
            assert_eq!(state.count_by_role(SubAgentRole::Coder), 1);
            assert!(state.finish_agent("coder-1", SubAgentStatus::Completed).is_ok());
            assert_eq!(state.completed_total, 1);
            assert!(state.active.is_empty());
        }
    }
}
