//! Module `agent_orchestrator::tester::tester_types`.
//!
//! Domain responsibility: unit/integration test suite targets, failure parsing
//! summaries, flakiness retries, and pass/fail gate outputs for the Tester agent.

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};

/// Scope of automated test execution dispatched by the Tester sub-agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TestSuiteKind {
    #[default]
    Unit,
    Integration,
    DocTests,
    EndToEnd,
}

/// Specification of a single test run target executed inside the sandbox PTY.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestRunTarget {
    pub target_id: String,
    pub crate_or_package: String,
    pub kind: TestSuiteKind,
    pub filter_pattern: Option<String>,
    pub timeout_secs: u64,
}

impl TestRunTarget {
    /// Validates non-empty target ID, package name, and positive timeout.
    pub fn validate(&self) -> Result<()> {
        if self.target_id.trim().is_empty() || self.crate_or_package.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "test target_id and crate_or_package cannot be empty".to_owned(),
            ));
        }
        if self.timeout_secs == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "test target timeout_secs must be greater than zero".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Single failing test case extracted from `cargo test` / test-runner output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FailingTestCase {
    pub test_name: String,
    pub module_path: String,
    pub assertion_excerpt: String,
}

/// Aggregate execution result produced after running a [`TestRunTarget`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestSuiteReport {
    pub target_id: String,
    pub passed: usize,
    pub failed: usize,
    pub ignored: usize,
    pub duration_ms: u64,
    pub failures: Vec<FailingTestCase>,
}

impl TestSuiteReport {
    /// Returns `true` when zero tests failed and at least one test executed.
    #[must_use]
    pub const fn is_clean_pass(&self) -> bool {
        self.failed == 0 && self.passed > 0 && self.failures.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_test_targets_and_evaluates_reports() -> Result<()> {
        let target = TestRunTarget {
            target_id: "unit-editor-core".to_owned(),
            crate_or_package: "editor_core".to_owned(),
            kind: TestSuiteKind::Unit,
            filter_pattern: Some("rope::".to_owned()),
            timeout_secs: 120,
        };
        target.validate()?;

        let clean = TestSuiteReport {
            target_id: "unit-editor-core".to_owned(),
            passed: 48,
            failed: 0,
            ignored: 0,
            duration_ms: 820,
            failures: Vec::new(),
        };
        assert!(clean.is_clean_pass());

        let failed = TestSuiteReport {
            failed: 1,
            failures: vec![FailingTestCase {
                test_name: "rope::anchor::remaps".to_owned(),
                module_path: "editor_core::rope::anchor".to_owned(),
                assertion_excerpt: "left != right".to_owned(),
            }],
            ..clean
        };
        assert!(!failed.is_clean_pass());
        Ok(())
    }
}
