//! Module `agent_orchestrator::subagents::subagents_config`.
//!
//! Domain responsibility: parallel sub-agent pool sizing, per-role execution
//! quotas, Git worktree isolation enforcement, and idle reclamation timeouts.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};
use crate::subagents::subagents_engine::SubAgentRole;
use crate::subagents::subagents_types::{SubAgentQuota, WorktreeIsolationMode};

/// Fleet-wide limits and isolation defaults governing spawned specialist sub-agents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubAgentsConfig {
    pub max_concurrent_subagents: usize,
    pub default_isolation: WorktreeIsolationMode,
    pub role_quotas: BTreeMap<String, SubAgentQuota>,
    pub cleanup_worktrees_on_success: bool,
    pub idle_terminate_secs: u64,
}

impl Default for SubAgentsConfig {
    fn default() -> Self {
        let mut role_quotas = BTreeMap::new();
        role_quotas.insert(
            "architect".to_owned(),
            SubAgentQuota::default_for_role(SubAgentRole::Architect),
        );
        role_quotas.insert(
            "coder".to_owned(),
            SubAgentQuota::default_for_role(SubAgentRole::Coder),
        );
        role_quotas.insert(
            "reviewer".to_owned(),
            SubAgentQuota::default_for_role(SubAgentRole::Reviewer),
        );
        role_quotas.insert(
            "tester".to_owned(),
            SubAgentQuota::default_for_role(SubAgentRole::Tester),
        );
        role_quotas.insert(
            "browser_qa".to_owned(),
            SubAgentQuota::default_for_role(SubAgentRole::BrowserQa),
        );
        Self {
            max_concurrent_subagents: 4,
            default_isolation: WorktreeIsolationMode::DedicatedWorktree,
            role_quotas,
            cleanup_worktrees_on_success: true,
            idle_terminate_secs: 600,
        }
    }
}

impl SubAgentsConfig {
    /// Validates concurrency caps, timeout bounds, and every configured role quota.
    pub fn validate(&self) -> Result<()> {
        if self.max_concurrent_subagents == 0 || self.idle_terminate_secs == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "subagents max_concurrent_subagents and idle_terminate_secs must be > 0"
                    .to_owned(),
            ));
        }
        for quota in self.role_quotas.values() {
            quota.validate()?;
        }
        Ok(())
    }

    /// Looks up configured quota for `role`, falling back to role defaults.
    #[must_use]
    pub fn quota_for(&self, role: SubAgentRole) -> SubAgentQuota {
        let key = match role {
            SubAgentRole::Architect => "architect",
            SubAgentRole::Coder => "coder",
            SubAgentRole::Reviewer => "reviewer",
            SubAgentRole::Tester => "tester",
            SubAgentRole::BrowserQa => "browser_qa",
        };
        self.role_quotas
            .get(key)
            .copied()
            .unwrap_or_else(|| SubAgentQuota::default_for_role(role))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_subagent_pool_and_role_quotas() -> Result<()> {
        let cfg = SubAgentsConfig::default();
        cfg.validate()?;
        assert!(cfg.quota_for(SubAgentRole::Coder).allow_shell_tools);
        assert!(!cfg.quota_for(SubAgentRole::Architect).allow_shell_tools);

        let zero = SubAgentsConfig {
            max_concurrent_subagents: 0,
            ..cfg
        };
        assert!(zero.validate().is_err());
        Ok(())
    }
}
