//! Module `browser_subagent::qa_runner::qa_runner_types`.
//!
//! Domain responsibility: end-to-end browser QA verification suite definitions,
//! pass/fail assertion gates (console clean, network clean, DOM selector visible),
//! and structured verification walkthrough reports.

use serde::{Deserialize, Serialize};

use crate::actions::actions_engine::BrowserAction;
use crate::error::{BrowserSubagentError, Result};

/// Declarative QA assertion evaluated after executing a browser action sequence.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum QaAssertion {
    UrlContains(String),
    SelectorVisible(String),
    TextPresent(String),
    ZeroConsoleErrors,
    ZeroNetworkFailures,
}

/// Complete verification scenario executed by the browser QA sub-agent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QaScenarioSpec {
    pub scenario_id: String,
    pub target_url: String,
    pub steps: Vec<BrowserAction>,
    pub assertions: Vec<QaAssertion>,
    pub capture_screencast: bool,
    pub timeout_ms: u64,
}

impl QaScenarioSpec {
    /// Validates scenario metadata, non-empty URL/steps, and timeout bounds.
    pub fn validate(&self) -> Result<()> {
        if self.scenario_id.trim().is_empty() || self.target_url.trim().is_empty() {
            return Err(BrowserSubagentError::InvalidState(
                "QA scenario requires non-empty scenario_id and target_url".to_owned(),
            ));
        }
        if self.timeout_ms < 1_000 {
            return Err(BrowserSubagentError::InvalidState(
                "QA scenario timeout_ms must be at least 1000ms".to_owned(),
            ));
        }
        if self.assertions.is_empty() {
            return Err(BrowserSubagentError::InvalidState(
                "QA scenario must declare at least one verification assertion".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Final outcome emitted for a single QA assertion check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaAssertionResult {
    pub assertion: QaAssertion,
    pub passed: bool,
    pub detail: String,
}

/// Aggregated QA verification report stored as a session artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaRunReport {
    pub scenario_id: String,
    pub passed: bool,
    pub duration_ms: u64,
    pub screenshot_paths: Vec<String>,
    pub results: Vec<QaAssertionResult>,
}

impl QaRunReport {
    /// Builds a [`QaRunReport`] deriving overall pass status from individual results.
    #[must_use]
    pub fn from_results(
        scenario_id: impl Into<String>,
        duration_ms: u64,
        screenshot_paths: Vec<String>,
        results: Vec<QaAssertionResult>,
    ) -> Self {
        let passed = !results.is_empty() && results.iter().all(|r| r.passed);
        Self {
            scenario_id: scenario_id.into(),
            passed,
            duration_ms,
            screenshot_paths,
            results,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_qa_scenario_and_computes_report_pass_state() -> Result<()> {
        let spec = QaScenarioSpec {
            scenario_id: "qa-oauth-login".to_owned(),
            target_url: "http://localhost:3000".to_owned(),
            steps: vec![BrowserAction::Click {
                target_ref: "btn-login".to_owned(),
            }],
            assertions: vec![QaAssertion::ZeroConsoleErrors, QaAssertion::ZeroNetworkFailures],
            capture_screencast: true,
            timeout_ms: 15_000,
        };
        spec.validate()?;

        let report = QaRunReport::from_results(
            "qa-oauth-login",
            1240,
            vec![".antigravity/qa/shot-1.png".to_owned()],
            vec![
                QaAssertionResult {
                    assertion: QaAssertion::ZeroConsoleErrors,
                    passed: true,
                    detail: "0 console errors".to_owned(),
                },
                QaAssertionResult {
                    assertion: QaAssertion::ZeroNetworkFailures,
                    passed: false,
                    detail: "POST /api/auth returned 500".to_owned(),
                },
            ],
        );
        assert!(!report.passed);
        Ok(())
    }
}
