//! Module `agent_orchestrator::tester::tester_engine`.
//!
//! Domain responsibility: Tester specialist engine that plans scoped Cargo
//! verification commands, parses libtest stdout summaries, detects regressions
//! against prior baselines, and flags flaky tests across repeated runs.

use crate::error::{AgentOrchestratorError, Result};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use tracing::debug;

/// Outcome recorded for a single unit or integration test case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TestOutcome {
    Passed,
    Failed,
    Ignored,
}

/// Structured command emitted for execution inside the workspace sandbox.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestCommand {
    pub program: String,
    pub args: Vec<String>,
    pub label: String,
}

/// Parsed test run report emitted from Cargo/libtest output.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TestRunReport {
    pub run_id: String,
    pub cases: BTreeMap<String, TestOutcome>,
    pub passed: usize,
    pub failed: usize,
    pub ignored: usize,
}

/// Regression delta between a baseline and candidate [`TestRunReport`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegressionReport {
    pub new_failures: Vec<String>,
    pub fixed_tests: Vec<String>,
    pub dropped_tests: Vec<String>,
    pub newly_ignored: Vec<String>,
}

/// Engine supporting scoped test planning and result analysis.
#[derive(Debug, Clone, Default)]
pub struct TesterEngine {
    include_clippy: bool,
    workspace_mode_threshold: usize,
}

impl TesterEngine {
    /// Creates a new Tester engine.
    pub fn new(include_clippy: bool, workspace_mode_threshold: usize) -> Result<Self> {
        if workspace_mode_threshold == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "workspace_mode_threshold must be greater than zero".to_owned(),
            ));
        }
        debug!(
            target: "agent_orchestrator",
            include_clippy,
            workspace_mode_threshold,
            "initialized TesterEngine"
        );
        Ok(Self {
            include_clippy,
            workspace_mode_threshold,
        })
    }

    /// Generates scoped Cargo verification commands for the impacted crates.
    #[must_use]
    pub fn plan_commands(&self, impacted_crates: &[String]) -> Vec<TestCommand> {
        let mut unique = BTreeSet::new();
        for name in impacted_crates {
            let trimmed = name.trim();
            if !trimmed.is_empty() {
                unique.insert(trimmed.to_owned());
            }
        }

        let mut cmds = Vec::new();
        if unique.is_empty() || unique.len() >= self.workspace_mode_threshold {
            cmds.push(TestCommand {
                program: "cargo".to_owned(),
                args: vec!["check".to_owned(), "--workspace".to_owned()],
                label: "workspace-check".to_owned(),
            });
            cmds.push(TestCommand {
                program: "cargo".to_owned(),
                args: vec!["test".to_owned(), "--workspace".to_owned()],
                label: "workspace-test".to_owned(),
            });
            if self.include_clippy {
                cmds.push(TestCommand {
                    program: "cargo".to_owned(),
                    args: vec![
                        "clippy".to_owned(),
                        "--workspace".to_owned(),
                        "--".to_owned(),
                        "-D".to_owned(),
                        "warnings".to_owned(),
                    ],
                    label: "workspace-clippy".to_owned(),
                });
            }
            return cmds;
        }

        let mut test_args = vec!["test".to_owned()];
        for crate_name in &unique {
            test_args.push("-p".to_owned());
            test_args.push(crate_name.clone());
        }
        cmds.push(TestCommand {
            program: "cargo".to_owned(),
            args: test_args,
            label: "scoped-test".to_owned(),
        });

        if self.include_clippy {
            let mut clippy_args = vec!["clippy".to_owned()];
            for crate_name in &unique {
                clippy_args.push("-p".to_owned());
                clippy_args.push(crate_name.clone());
            }
            clippy_args.push("--".to_owned());
            clippy_args.push("-D".to_owned());
            clippy_args.push("warnings".to_owned());
            cmds.push(TestCommand {
                program: "cargo".to_owned(),
                args: clippy_args,
                label: "scoped-clippy".to_owned(),
            });
        }

        cmds
    }

    /// Parses standard Rust libtest output lines (`test name ... ok|FAILED|ignored`).
    #[must_use]
    pub fn parse_libtest_output(&self, run_id: &str, stdout: &str) -> TestRunReport {
        let mut cases = BTreeMap::new();
        for line in stdout.lines() {
            let trimmed = line.trim();
            let Some(rest) = trimmed.strip_prefix("test ") else {
                continue;
            };
            let Some((name, status_raw)) = rest.rsplit_once(" ... ") else {
                continue;
            };
            let outcome = match status_raw.trim() {
                "ok" => TestOutcome::Passed,
                "FAILED" => TestOutcome::Failed,
                s if s.starts_with("ignored") => TestOutcome::Ignored,
                _ => continue,
            };
            cases.insert(name.trim().to_owned(), outcome);
        }

        let mut passed = 0usize;
        let mut failed = 0usize;
        let mut ignored = 0usize;
        for outcome in cases.values() {
            match outcome {
                TestOutcome::Passed => passed = passed.saturating_add(1),
                TestOutcome::Failed => failed = failed.saturating_add(1),
                TestOutcome::Ignored => ignored = ignored.saturating_add(1),
            }
        }

        TestRunReport {
            run_id: run_id.to_owned(),
            cases,
            passed,
            failed,
            ignored,
        }
    }

    /// Compares a candidate run against a baseline run to highlight regressions.
    #[must_use]
    pub fn diff_runs(&self, baseline: &TestRunReport, candidate: &TestRunReport) -> RegressionReport {
        let mut new_failures = Vec::new();
        let mut fixed_tests = Vec::new();
        let mut dropped_tests = Vec::new();
        let mut newly_ignored = Vec::new();

        for (name, &base_status) in &baseline.cases {
            match candidate.cases.get(name) {
                None => dropped_tests.push(name.clone()),
                Some(&cand_status) => {
                    if cand_status == TestOutcome::Failed && base_status != TestOutcome::Failed {
                        new_failures.push(name.clone());
                    } else if cand_status == TestOutcome::Passed
                        && base_status == TestOutcome::Failed
                    {
                        fixed_tests.push(name.clone());
                    } else if cand_status == TestOutcome::Ignored
                        && base_status != TestOutcome::Ignored
                    {
                        newly_ignored.push(name.clone());
                    }
                }
            }
        }
        for (name, &cand_status) in &candidate.cases {
            if !baseline.cases.contains_key(name) && cand_status == TestOutcome::Failed {
                new_failures.push(name.clone());
            }
        }

        RegressionReport {
            new_failures,
            fixed_tests,
            dropped_tests,
            newly_ignored,
        }
    }

    /// Identifies test names that both passed and failed across the supplied runs.
    #[must_use]
    pub fn detect_flaky(&self, runs: &[TestRunReport]) -> Vec<String> {
        let mut seen_pass = BTreeSet::new();
        let mut seen_fail = BTreeSet::new();
        for run in runs {
            for (name, &outcome) in &run.cases {
                match outcome {
                    TestOutcome::Passed => {
                        seen_pass.insert(name.as_str());
                    }
                    TestOutcome::Failed => {
                        seen_fail.insert(name.as_str());
                    }
                    TestOutcome::Ignored => {}
                }
            }
        }
        seen_pass
            .intersection(&seen_fail)
            .map(|s| (*s).to_owned())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_libtest_and_detects_regression_and_flakes() -> Result<()> {
        let tester = TesterEngine::new(true, 4)?;
        let base_out = "\
test alpha::one ... ok\n\
test alpha::two ... FAILED\n\
test alpha::three ... ok\n";
        let cand_out = "\
test alpha::one ... FAILED\n\
test alpha::two ... ok\n\
test alpha::three ... ignored\n";

        let base = tester.parse_libtest_output("r1", base_out);
        let cand = tester.parse_libtest_output("r2", cand_out);
        assert_eq!(base.passed, 2);
        assert_eq!(base.failed, 1);

        let diff = tester.diff_runs(&base, &cand);
        assert_eq!(diff.new_failures, vec!["alpha::one"]);
        assert_eq!(diff.fixed_tests, vec!["alpha::two"]);
        assert_eq!(diff.newly_ignored, vec!["alpha::three"]);

        let flaky = tester.detect_flaky(&[base, cand]);
        assert_eq!(flaky, vec!["alpha::one", "alpha::two"]);
        Ok(())
    }

    #[test]
    fn switches_to_workspace_mode_above_threshold() -> Result<()> {
        let tester = TesterEngine::new(false, 2)?;
        let scoped = tester.plan_commands(&["editor_core".to_owned()]);
        assert_eq!(scoped[0].label, "scoped-test");

        let full = tester.plan_commands(&["editor_core".to_owned(), "gpui_shell".to_owned()]);
        assert_eq!(full[0].label, "workspace-check");
        Ok(())
    }
}
