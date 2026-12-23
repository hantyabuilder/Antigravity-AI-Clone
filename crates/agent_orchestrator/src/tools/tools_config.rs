//! Module `agent_orchestrator::tools::tools_config`.
//!
//! Domain responsibility: tool-call dispatch timeouts, parallel tool batch caps,
//! domain-level approval policies, and audit ring retention settings.

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};
use crate::tools::tools_types::ApprovalGate;

/// Policy governing agent-invoked tools across filesystem, PTY, VCS, and MCP domains.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolsConfig {
    pub max_parallel_calls_per_turn: usize,
    pub default_timeout_ms: u64,
    pub max_output_bytes: usize,
    pub max_audit_history: usize,
    pub terminal_approval: ApprovalGate,
    pub git_mutation_approval: ApprovalGate,
}

impl Default for ToolsConfig {
    fn default() -> Self {
        Self {
            max_parallel_calls_per_turn: 8,
            default_timeout_ms: 60_000,
            max_output_bytes: 512 * 1024,
            max_audit_history: 2_048,
            terminal_approval: ApprovalGate::RequireUserApproval,
            git_mutation_approval: ApprovalGate::NotifyOnly,
        }
    }
}

impl ToolsConfig {
    /// Validates positive concurrency, output size caps, and timeout durations.
    pub fn validate(&self) -> Result<()> {
        if self.max_parallel_calls_per_turn == 0
            || self.default_timeout_ms == 0
            || self.max_output_bytes == 0
            || self.max_audit_history == 0
        {
            return Err(AgentOrchestratorError::InvalidState(
                "tools parallel cap, timeout, output cap, and audit capacity must be > 0"
                    .to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_tools_config_limits() -> Result<()> {
        ToolsConfig::default().validate()?;
        let zero = ToolsConfig {
            max_output_bytes: 0,
            ..ToolsConfig::default()
        };
        assert!(zero.validate().is_err());
        Ok(())
    }
}
