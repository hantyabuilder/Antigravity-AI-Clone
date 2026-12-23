//! Browser QA assertion runner validating HTTP health, console errors, network, and DOM content.

use serde::{Deserialize, Serialize};
use tracing::info;

use crate::error::{BrowserSubagentError, Result};

/// Browser console severity captured during an automated QA session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConsoleSeverity {
    Log,
    Info,
    Warn,
    Error,
}

/// Captured browser console entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsoleMessage {
    pub severity: ConsoleSeverity,
    pub text: String,
}

/// Captured failed network request recorded during page load or interaction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NetworkFailure {
    pub url: String,
    pub status: Option<u16>,
    pub reason: String,
}

/// Aggregated page observation evaluated by [`QaRunnerEngine`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaPageSnapshot {
    pub url: String,
    pub title: String,
    pub http_status: u16,
    pub visible_text: String,
    pub present_selectors: Vec<String>,
    pub console: Vec<ConsoleMessage>,
    pub network_failures: Vec<NetworkFailure>,
}

/// Declarative QA assertion executed against a [`QaPageSnapshot`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum QaAssertion {
    HttpStatus2xx,
    ZeroConsoleErrors,
    ZeroNetworkFailures,
    TitleContains(String),
    TextContains(String),
    SelectorPresent(String),
}

/// Outcome of a single executed [`QaAssertion`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaCheckResult {
    pub assertion: String,
    pub passed: bool,
    pub detail: String,
}

/// Full QA suite report returned by [`QaRunnerEngine::run`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QaReport {
    pub url: String,
    pub passed_count: usize,
    pub failed_count: usize,
    pub checks: Vec<QaCheckResult>,
}

impl QaReport {
    /// Returns `true` when every registered QA assertion passed.
    #[must_use]
    pub fn all_passed(&self) -> bool {
        self.failed_count == 0
    }
}

/// Executes declarative browser QA checks deterministically over captured page snapshots.
#[derive(Debug, Clone, Default)]
pub struct QaRunnerEngine {
    assertions: Vec<QaAssertion>,
}

impl QaRunnerEngine {
    /// Creates an empty QA assertion runner.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends an assertion to the QA checklist.
    pub fn add_assertion(&mut self, assertion: QaAssertion) {
        self.assertions.push(assertion);
    }

    /// Evaluates every registered assertion against `snapshot`.
    pub fn run(&self, snapshot: &QaPageSnapshot) -> Result<QaReport> {
        if self.assertions.is_empty() {
            return Err(BrowserSubagentError::InvalidState(
                "QA runner requires at least one assertion".to_owned(),
            ));
        }

        let mut checks = Vec::with_capacity(self.assertions.len());
        let mut passed_count = 0usize;

        for assertion in &self.assertions {
            let result = evaluate_assertion(assertion, snapshot);
            if result.passed {
                passed_count = passed_count.saturating_add(1);
            }
            checks.push(result);
        }

        let failed_count = checks.len().saturating_sub(passed_count);
        info!(
            target: "browser_subagent",
            url = %snapshot.url,
            passed_count,
            failed_count,
            "completed browser QA assertion run"
        );
        Ok(QaReport {
            url: snapshot.url.clone(),
            passed_count,
            failed_count,
            checks,
        })
    }
}

fn evaluate_assertion(assertion: &QaAssertion, snap: &QaPageSnapshot) -> QaCheckResult {
    match assertion {
        QaAssertion::HttpStatus2xx => {
            let passed = (200..300).contains(&snap.http_status);
            QaCheckResult {
                assertion: "HttpStatus2xx".to_owned(),
                passed,
                detail: format!("observed HTTP {}", snap.http_status),
            }
        }
        QaAssertion::ZeroConsoleErrors => {
            let errs: Vec<&str> = snap
                .console
                .iter()
                .filter(|c| c.severity == ConsoleSeverity::Error)
                .map(|c| c.text.as_str())
                .collect();
            QaCheckResult {
                assertion: "ZeroConsoleErrors".to_owned(),
                passed: errs.is_empty(),
                detail: if errs.is_empty() {
                    "no console errors".to_owned()
                } else {
                    errs.join(" | ")
                },
            }
        }
        QaAssertion::ZeroNetworkFailures => QaCheckResult {
            assertion: "ZeroNetworkFailures".to_owned(),
            passed: snap.network_failures.is_empty(),
            detail: format!("{} failed requests", snap.network_failures.len()),
        },
        QaAssertion::TitleContains(needle) => QaCheckResult {
            assertion: format!("TitleContains({needle})"),
            passed: snap.title.contains(needle),
            detail: format!("title='{}'", snap.title),
        },
        QaAssertion::TextContains(needle) => QaCheckResult {
            assertion: format!("TextContains({needle})"),
            passed: snap.visible_text.contains(needle),
            detail: if snap.visible_text.contains(needle) {
                "text matched".to_owned()
            } else {
                format!("'{needle}' missing from page text")
            },
        },
        QaAssertion::SelectorPresent(selector) => QaCheckResult {
            assertion: format!("SelectorPresent({selector})"),
            passed: snap.present_selectors.iter().any(|s| s == selector),
            detail: if snap.present_selectors.iter().any(|s| s == selector) {
                "selector present".to_owned()
            } else {
                format!("selector '{selector}' absent")
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_passing_and_failing_qa_assertions() -> Result<()> {
        let mut runner = QaRunnerEngine::new();
        runner.add_assertion(QaAssertion::HttpStatus2xx);
        runner.add_assertion(QaAssertion::ZeroConsoleErrors);
        runner.add_assertion(QaAssertion::ZeroNetworkFailures);
        runner.add_assertion(QaAssertion::SelectorPresent("#mission-control".to_owned()));

        let snap = QaPageSnapshot {
            url: "http://localhost:3000".to_owned(),
            title: "Antigravity".to_owned(),
            http_status: 200,
            visible_text: "Ready".to_owned(),
            present_selectors: vec!["#mission-control".to_owned()],
            console: vec![ConsoleMessage {
                severity: ConsoleSeverity::Error,
                text: "ReferenceError: x".to_owned(),
            }],
            network_failures: Vec::new(),
        };

        let report = runner.run(&snap)?;
        assert!(!report.all_passed());
        assert_eq!(report.passed_count, 3);
        assert_eq!(report.failed_count, 1);
        Ok(())
    }
}
