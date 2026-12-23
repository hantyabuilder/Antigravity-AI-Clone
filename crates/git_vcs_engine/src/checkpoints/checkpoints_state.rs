//! Module `git_vcs_engine::checkpoints::checkpoints_state`.
//!
//! Domain responsibility: active shadow checkpoint ledger tracking total retained
//! snapshot count, latest checkpoint ID, and rollback-in-progress guardrails.

use serde::{Deserialize, Serialize};

use crate::checkpoints::checkpoints_config::CheckpointsConfig;
use crate::checkpoints::checkpoints_types::CheckpointTrigger;
use crate::error::{GitVcsEngineError, Result};

/// Live bookkeeping state for agent shadow Git checkpoints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckpointsState {
    pub retained_ids: Vec<String>,
    pub max_retained: usize,
    pub last_trigger: Option<CheckpointTrigger>,
    pub total_rollbacks_executed: u64,
    pub rollback_in_progress: bool,
}

impl CheckpointsState {
    /// Initializes checkpoint state validated against `config`.
    pub fn from_config(config: &CheckpointsConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            retained_ids: Vec::new(),
            max_retained: config.retention.max_retained_checkpoints.max(1),
            last_trigger: None,
            total_rollbacks_executed: 0,
            rollback_in_progress: false,
        })
    }

    /// Pushes a newly committed shadow checkpoint ID and prunes oldest IDs over cap.
    pub fn push_checkpoint(&mut self, id: impl Into<String>, trigger: CheckpointTrigger) -> Vec<String> {
        self.retained_ids.push(id.into());
        self.last_trigger = Some(trigger);
        let mut evicted = Vec::new();
        while self.retained_ids.len() > self.max_retained {
            evicted.push(self.retained_ids.remove(0));
        }
        evicted
    }

    /// Marks rollback active if no other rollback is already executing.
    pub fn begin_rollback(&mut self) -> Result<()> {
        if self.rollback_in_progress {
            return Err(GitVcsEngineError::InvalidState(
                "checkpoint rollback already in progress".to_owned(),
            ));
        }
        self.rollback_in_progress = true;
        Ok(())
    }

    /// Completes active rollback and increments counter.
    pub fn finish_rollback(&mut self) {
        self.rollback_in_progress = false;
        self.total_rollbacks_executed = self.total_rollbacks_executed.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prunes_oldest_checkpoints_beyond_max_retained() {
        let mut cfg = CheckpointsConfig::default();
        cfg.retention.max_retained_checkpoints = 2;
        let mut st = CheckpointsState::from_config(&cfg).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            assert!(state.push_checkpoint("cp-1", CheckpointTrigger::BeforeAgentTurn).is_empty());
            assert!(state.push_checkpoint("cp-2", CheckpointTrigger::BeforeToolWriteBatch).is_empty());
            let evicted = state.push_checkpoint("cp-3", CheckpointTrigger::ManualUserSnapshot);
            assert_eq!(evicted, vec!["cp-1".to_owned()]);
            assert_eq!(state.retained_ids, vec!["cp-2".to_owned(), "cp-3".to_owned()]);
        }
    }
}
