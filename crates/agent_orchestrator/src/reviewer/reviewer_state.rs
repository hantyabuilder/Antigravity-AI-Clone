//! Module `agent_orchestrator::reviewer::reviewer_state`.
//!
//! Domain responsibility: accumulated static/semantic review findings, blocking
//! issue tallies, review verdict state machine, and turn-cap enforcement.

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};
use crate::reviewer::reviewer_config::ReviewerConfig;
use crate::reviewer::reviewer_types::{ReviewFinding, ReviewSeverity, ReviewVerdict};

/// Mutable state for an ongoing automated code review pass.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewerState {
    pub review_round: usize,
    pub max_review_rounds: usize,
    pub findings: Vec<ReviewFinding>,
    pub verdict: Option<ReviewVerdict>,
    pub block_on_major: bool,
}

impl ReviewerState {
    /// Initializes reviewer state bounded by `config`.
    pub fn from_config(config: &ReviewerConfig) -> Result<Self> {
        if config.max_findings_per_pass == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "reviewer max_findings_per_pass must be >= 1".to_owned(),
            ));
        }

        Ok(Self {
            review_round: 1,
            max_review_rounds: config.max_review_rounds.max(1),
            findings: Vec::new(),
            verdict: None,
            block_on_major: config.block_on_major_findings,
        })
    }

    /// Appends a finding up to `max_findings` capacity.
    pub fn push_finding(&mut self, finding: ReviewFinding, max_findings: usize) -> Result<()> {
        if self.findings.len() >= max_findings {
            return Err(AgentOrchestratorError::InvalidState(
                "review findings cap exceeded".to_owned(),
            ));
        }
        self.findings.push(finding);
        Ok(())
    }

    /// Evaluates accumulated findings and seals the current round verdict.
    pub fn finalize_verdict(&mut self) -> ReviewVerdict {
        let has_blocker = self.findings.iter().any(|f| {
            matches!(f.severity, ReviewSeverity::Critical)
                || (self.block_on_major && matches!(f.severity, ReviewSeverity::Major))
        });
        let decision = if has_blocker {
            ReviewVerdict::ChangesRequested
        } else {
            ReviewVerdict::Approved
        };
        self.verdict = Some(decision);
        decision
    }

    /// Advances to the next review round if retry budget allows.
    pub fn next_round(&mut self) -> Result<usize> {
        if self.review_round >= self.max_review_rounds {
            return Err(AgentOrchestratorError::InvalidState(
                "maximum automated review rounds reached".to_owned(),
            ));
        }
        self.review_round = self.review_round.saturating_add(1);
        self.findings.clear();
        self.verdict = None;
        Ok(self.review_round)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reviewer::reviewer_types::ReviewCategory;

    #[test]
    fn critical_or_major_finding_blocks_approval_depending_on_policy() {
        let cfg = ReviewerConfig::default();
        let mut st = ReviewerState::from_config(&cfg).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            assert!(
                state
                    .push_finding(
                        ReviewFinding {
                            file_path: "src/lib.rs".to_owned(),
                            line: Some(12),
                            severity: ReviewSeverity::Critical,
                            category: ReviewCategory::SafetyInvariant,
                            message: "avoid panic helper".to_owned(),
                            suggested_fix: Some("return Result".to_owned()),
                        },
                        cfg.max_findings_per_pass
                    )
                    .is_ok()
            );
            assert_eq!(state.finalize_verdict(), ReviewVerdict::ChangesRequested);
        }
    }
}
