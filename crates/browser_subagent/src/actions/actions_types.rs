//! Module `browser_subagent::actions::actions_types`.
//!
//! Domain responsibility: browser QA step retry policies, action batch execution
//! summaries, and screenshot/DOM-verify checkpoint triggers around [`crate::actions`].

use serde::{Deserialize, Serialize};

use crate::actions::actions_engine::BrowserAction;
use crate::error::{BrowserSubagentError, Result};

/// Post-action stabilization strategy waited on before advancing to the next browser step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ActionSettleMode {
    /// Proceed immediately after CDP dispatch acknowledges.
    Immediate,
    /// Wait briefly for DOM animations and microtasks to settle.
    #[default]
    DomSettled,
    /// Wait for active XHR/Fetch count to drop to zero (up to timeout).
    NetworkIdle,
}

/// Annotated action step pairing a [`BrowserAction`] with settle and capture flags.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlannedActionStep {
    pub step_id: String,
    pub action: BrowserAction,
    pub settle: ActionSettleMode,
    pub capture_screenshot_after: bool,
    pub max_attempts: u8,
}

impl PlannedActionStep {
    /// Validates step identifiers and retry count bounds.
    pub fn validate(&self) -> Result<()> {
        if self.step_id.trim().is_empty() {
            return Err(BrowserSubagentError::InvalidState(
                "browser action step_id cannot be empty".to_owned(),
            ));
        }
        if self.max_attempts == 0 || self.max_attempts > 5 {
            return Err(BrowserSubagentError::InvalidState(
                "browser action max_attempts must be within 1..=5".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Aggregate report summarizing a multi-step browser QA verification batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionBatchSummary {
    pub total_steps: usize,
    pub succeeded_steps: usize,
    pub failed_step_id: Option<String>,
    pub screenshots_captured: usize,
}

impl ActionBatchSummary {
    /// Returns `true` when every planned step completed successfully.
    #[must_use]
    pub const fn all_passed(&self) -> bool {
        self.failed_step_id.is_none() && self.succeeded_steps == self.total_steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_action_steps_and_batch_summary() -> Result<()> {
        let step = PlannedActionStep {
            step_id: "step-login-click".to_owned(),
            action: BrowserAction::Click {
                target_ref: "e12".to_owned(),
            },
            settle: ActionSettleMode::DomSettled,
            capture_screenshot_after: true,
            max_attempts: 2,
        };
        step.validate()?;

        let ok = ActionBatchSummary {
            total_steps: 3,
            succeeded_steps: 3,
            failed_step_id: None,
            screenshots_captured: 2,
        };
        assert!(ok.all_passed());
        Ok(())
    }
}
