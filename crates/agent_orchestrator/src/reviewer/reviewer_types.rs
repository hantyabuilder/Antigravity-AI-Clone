//! Module `agent_orchestrator::reviewer::reviewer_types`.
//!
//! Domain responsibility: automated code-review severity classifications,
//! anchored diff findings, policy rule checks, and merge-readiness verdicts
//! emitted by the Reviewer specialist agent.

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};

/// Urgency level of a code-review finding emitted against a patchset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewSeverity {
    Nit,
    Suggestion,
    Warning,
    Blocker,
}

/// Engineering quality dimension targeted by a review check.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewCategory {
    Correctness,
    Security,
    Performance,
    ErrorHandling,
    MsrvCompatibility,
    TestCoverage,
}

/// Single localized finding anchored to a file and 1-based line span.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewFinding {
    pub finding_id: String,
    pub severity: ReviewSeverity,
    pub category: ReviewCategory,
    pub file_path: String,
    pub start_line: usize,
    pub end_line: usize,
    pub message: String,
    pub suggested_fix: Option<String>,
}

impl ReviewFinding {
    /// Validates finding metadata and 1-based non-inverted line spans.
    pub fn validate(&self) -> Result<()> {
        if self.finding_id.trim().is_empty()
            || self.file_path.trim().is_empty()
            || self.message.trim().is_empty()
        {
            return Err(AgentOrchestratorError::InvalidState(
                "review finding id, file_path, and message cannot be empty".to_owned(),
            ));
        }
        if self.start_line == 0 || self.end_line < self.start_line {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "review finding line range {}..={} is invalid",
                self.start_line, self.end_line
            )));
        }
        Ok(())
    }
}

/// Overall gate verdict emitted after evaluating all findings in a review pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewVerdict {
    Approved,
    ApprovedWithSuggestions,
    RequestChanges,
}

/// Structured review report aggregating findings and deterministic approval status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReviewReport {
    pub task_id: String,
    pub target_branch_or_ref: String,
    pub findings: Vec<ReviewFinding>,
    pub verdict: ReviewVerdict,
    pub summary: String,
}

impl ReviewReport {
    /// Derives [`ReviewVerdict`] deterministically from finding severities.
    #[must_use]
    pub fn compute_verdict(findings: &[ReviewFinding]) -> ReviewVerdict {
        if findings
            .iter()
            .any(|f| f.severity == ReviewSeverity::Blocker)
        {
            return ReviewVerdict::RequestChanges;
        }
        if findings.is_empty() {
            ReviewVerdict::Approved
        } else {
            ReviewVerdict::ApprovedWithSuggestions
        }
    }

    /// Counts blocking defects that must be fixed before DAG progression.
    #[must_use]
    pub fn blocker_count(&self) -> usize {
        self.findings
            .iter()
            .filter(|f| f.severity == ReviewSeverity::Blocker)
            .count()
    }

    /// Validates all findings and verifies `verdict` does not approve a report with blockers.
    pub fn validate(&self) -> Result<()> {
        for finding in &self.findings {
            finding.validate()?;
        }
        if self.blocker_count() > 0 && self.verdict != ReviewVerdict::RequestChanges {
            return Err(AgentOrchestratorError::InvalidState(
                "review report with blockers must have RequestChanges verdict".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_review_verdict_and_rejects_approved_blockers() -> Result<()> {
        let blocker = ReviewFinding {
            finding_id: "rev-1".to_owned(),
            severity: ReviewSeverity::Blocker,
            category: ReviewCategory::ErrorHandling,
            file_path: "crates/agent_orchestrator/src/lib.rs".to_owned(),
            start_line: 12,
            end_line: 14,
            message: "Workspace forbids unwrap calls".to_owned(),
            suggested_fix: Some("Propagate error with ?".to_owned()),
        };
        assert_eq!(
            ReviewReport::compute_verdict(std::slice::from_ref(&blocker)),
            ReviewVerdict::RequestChanges
        );

        let inconsistent = ReviewReport {
            task_id: "t-1".to_owned(),
            target_branch_or_ref: "HEAD".to_owned(),
            findings: vec![blocker],
            verdict: ReviewVerdict::Approved,
            summary: "Bad approval".to_owned(),
        };
        assert!(inconsistent.validate().is_err());

        let clean = ReviewReport {
            task_id: "t-2".to_owned(),
            target_branch_or_ref: "HEAD".to_owned(),
            findings: Vec::new(),
            verdict: ReviewVerdict::Approved,
            summary: "LGTM".to_owned(),
        };
        clean.validate()?;
        Ok(())
    }
}
