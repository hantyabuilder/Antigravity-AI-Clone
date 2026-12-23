//! Module `agent_orchestrator::subagents::subagents_types`.
//!
//! Domain responsibility: sub-agent capability profiles, worktree isolation specs,
//! resource quotas, and lifecycle transition audits for specialist child agents.

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};
use crate::subagents::subagents_engine::{SubAgentRole, SubAgentStatus};

/// Isolation mode controlling filesystem and tool visibility for a child agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WorktreeIsolationMode {
    /// Dedicated ephemeral `git worktree` branch for parallel write isolation.
    #[default]
    DedicatedWorktree,
    /// Shared read-only view over the main workspace (no file writes allowed).
    ReadOnlySnapshot,
}

/// Resource and runtime quota bounding a single spawned sub-agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubAgentQuota {
    pub max_turns: u32,
    pub max_tokens: u64,
    pub max_wall_secs: u64,
    pub allow_shell_tools: bool,
    pub allow_browser_tools: bool,
}

impl SubAgentQuota {
    /// Returns tailored defaults for each specialist [`SubAgentRole`].
    #[must_use]
    pub fn default_for_role(role: SubAgentRole) -> Self {
        match role {
            SubAgentRole::Architect => Self {
                max_turns: 16,
                max_tokens: 80_000,
                max_wall_secs: 240,
                allow_shell_tools: false,
                allow_browser_tools: false,
            },
            SubAgentRole::Coder => Self {
                max_turns: 32,
                max_tokens: 160_000,
                max_wall_secs: 420,
                allow_shell_tools: true,
                allow_browser_tools: false,
            },
            SubAgentRole::Reviewer => Self {
                max_turns: 12,
                max_tokens: 64_000,
                max_wall_secs: 180,
                allow_shell_tools: false,
                allow_browser_tools: false,
            },
            SubAgentRole::Tester => Self {
                max_turns: 24,
                max_tokens: 96_000,
                max_wall_secs: 300,
                allow_shell_tools: true,
                allow_browser_tools: false,
            },
            SubAgentRole::BrowserQa => Self {
                max_turns: 24,
                max_tokens: 96_000,
                max_wall_secs: 300,
                allow_shell_tools: false,
                allow_browser_tools: true,
            },
        }
    }

    /// Validates quota invariants.
    pub fn validate(&self) -> Result<()> {
        if self.max_turns == 0 || self.max_tokens == 0 || self.max_wall_secs == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "sub-agent quota limits must all be positive".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Spawn specification passed when launching a specialist sub-agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubAgentSpawnSpec {
    pub role: SubAgentRole,
    pub task_summary: String,
    pub isolation: WorktreeIsolationMode,
    pub quota: SubAgentQuota,
    pub parent_session_id: String,
}

impl SubAgentSpawnSpec {
    /// Validates spawn parameters and verifies isolation compatibility with role writes.
    pub fn validate(&self) -> Result<()> {
        if self.task_summary.trim().is_empty() || self.parent_session_id.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "sub-agent spawn spec requires non-empty task_summary and parent_session_id"
                    .to_owned(),
            ));
        }
        if self.role == SubAgentRole::Coder
            && self.isolation == WorktreeIsolationMode::ReadOnlySnapshot
        {
            return Err(AgentOrchestratorError::InvalidState(
                "Coder sub-agent cannot run in ReadOnlySnapshot isolation".to_owned(),
            ));
        }
        self.quota.validate()
    }
}

/// Validates legal lifecycle transitions between [`SubAgentStatus`] states.
#[must_use]
pub fn is_valid_subagent_transition(from: SubAgentStatus, to: SubAgentStatus) -> bool {
    matches!(
        (from, to),
        (
            SubAgentStatus::Spawned,
            SubAgentStatus::Running | SubAgentStatus::Cancelled | SubAgentStatus::Failed
        ) | (
            SubAgentStatus::Running,
            SubAgentStatus::Completed | SubAgentStatus::Failed | SubAgentStatus::Cancelled
        )
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_spawn_specs_and_role_quotas() -> Result<()> {
        let spec = SubAgentSpawnSpec {
            role: SubAgentRole::BrowserQa,
            task_summary: "Verify OAuth redirect flow".to_owned(),
            isolation: WorktreeIsolationMode::ReadOnlySnapshot,
            quota: SubAgentQuota::default_for_role(SubAgentRole::BrowserQa),
            parent_session_id: "sess-1".to_owned(),
        };
        spec.validate()?;
        assert!(spec.quota.allow_browser_tools);
        assert!(is_valid_subagent_transition(
            SubAgentStatus::Spawned,
            SubAgentStatus::Running
        ));
        assert!(!is_valid_subagent_transition(
            SubAgentStatus::Completed,
            SubAgentStatus::Running
        ));
        Ok(())
    }
}
