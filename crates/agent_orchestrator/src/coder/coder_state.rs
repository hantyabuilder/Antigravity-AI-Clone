//! Module `agent_orchestrator::coder::coder_state`.
//!
//! Domain responsibility: Coder sub-agent execution phase, edit-batch attempt
//! budget tracking, staged file ledger, and compiler/test verification counters.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::coder::coder_config::CoderConfig;
use crate::coder::coder_types::{CoderVerifyOutcome, FilePatchKind};
use crate::error::{AgentOrchestratorError, Result};

/// Current execution stage of a specialist Coder turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoderPhase {
    #[default]
    ReadingContext,
    AuthoringEdits,
    RunningVerifier,
    AwaitingReview,
    Completed,
    BudgetExhausted,
}

/// Mutable state tracking one Coder patch-and-verify loop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderState {
    pub task_id: String,
    pub phase: CoderPhase,
    pub iterations_used: usize,
    pub max_iterations: usize,
    pub total_files_touched: BTreeSet<String>,
    pub total_lines_changed: usize,
    pub last_verify: Option<CoderVerifyOutcome>,
}

impl CoderState {
    /// Initializes Coder runtime state bounded by `config`.
    pub fn new(task_id: impl Into<String>, config: &CoderConfig) -> Result<Self> {
        let id = task_id.into();
        if id.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "coder task_id must not be empty".to_owned(),
            ));
        }

        Ok(Self {
            task_id: id,
            phase: CoderPhase::ReadingContext,
            iterations_used: 0,
            max_iterations: config.budget.max_compile_fix_rounds.max(1),
            total_files_touched: BTreeSet::new(),
            total_lines_changed: 0,
            last_verify: None,
        })
    }

    /// Records a file patch inside the current coder iteration.
    pub fn record_file_edit(
        &mut self,
        path: impl Into<String>,
        _kind: FilePatchKind,
        lines_changed: usize,
        max_files: usize,
    ) -> Result<()> {
        let file = path.into();
        if !self.total_files_touched.contains(&file) && self.total_files_touched.len() >= max_files {
            return Err(AgentOrchestratorError::InvalidState(
                "coder touched-file budget exceeded".to_owned(),
            ));
        }
        self.total_files_touched.insert(file);
        self.total_lines_changed = self.total_lines_changed.saturating_add(lines_changed);
        self.phase = CoderPhase::AuthoringEdits;
        Ok(())
    }

    /// Records compiler/test verification output and advances or exhausts iteration budget.
    pub fn record_verify_result(&mut self, outcome: CoderVerifyOutcome) {
        let passed = outcome.compile_passed && outcome.tests_passed;
        self.last_verify = Some(outcome);
        self.iterations_used = self.iterations_used.saturating_add(1);
        if passed {
            self.phase = CoderPhase::AwaitingReview;
        } else if self.iterations_used >= self.max_iterations {
            self.phase = CoderPhase::BudgetExhausted;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_file_budget_and_verify_iteration_outcomes() {
        let cfg = CoderConfig::default();
        let mut st = CoderState::new("task-76", &cfg).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            assert!(
                state
                    .record_file_edit("crates/editor_core/src/lib.rs", FilePatchKind::Modify, 12, 4)
                    .is_ok()
            );
            state.record_verify_result(CoderVerifyOutcome {
                compile_passed: true,
                tests_passed: true,
                diagnostics_remaining: 0,
                summary: "all tests green".to_owned(),
            });
            assert_eq!(state.phase, CoderPhase::AwaitingReview);
        }
    }
}
