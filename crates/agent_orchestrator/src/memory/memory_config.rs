//! Module `agent_orchestrator::memory::memory_config`.
//!
//! Domain responsibility: workspace memory retention caps, salience half-life,
//! conflict resolution defaults, and prompt token-injection limits.

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};
use crate::memory::memory_engine::DEFAULT_MEMORY_HALF_LIFE_MS;
use crate::memory::memory_types::ConflictResolution;

/// Runtime configuration controlling workspace & episodic agent memory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryConfig {
    pub max_stored_records: usize,
    pub default_injection_tokens: usize,
    pub salience_half_life_ms: u64,
    pub conflict_policy: ConflictResolution,
    pub auto_load_agents_md: bool,
    pub purge_task_scope_on_finish: bool,
}

impl Default for MemoryConfig {
    fn default() -> Self {
        Self {
            max_stored_records: 4_096,
            default_injection_tokens: 1_500,
            salience_half_life_ms: DEFAULT_MEMORY_HALF_LIFE_MS,
            conflict_policy: ConflictResolution::HigherScopeWins,
            auto_load_agents_md: true,
            purge_task_scope_on_finish: true,
        }
    }
}

impl MemoryConfig {
    /// Validates non-zero storage limits, injection token cap, and decay half-life.
    pub fn validate(&self) -> Result<()> {
        if self.max_stored_records == 0
            || self.default_injection_tokens == 0
            || self.salience_half_life_ms == 0
        {
            return Err(AgentOrchestratorError::InvalidState(
                "memory max_stored_records, default_injection_tokens, and half_life_ms must be > 0"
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
    fn validates_memory_config_bounds() -> Result<()> {
        MemoryConfig::default().validate()?;
        let zero = MemoryConfig {
            salience_half_life_ms: 0,
            ..MemoryConfig::default()
        };
        assert!(zero.validate().is_err());
        Ok(())
    }
}
