//! Module `telemetry_replay::eval_harness::eval_harness_types`.
//!
//! Domain responsibility: benchmark dataset classifications, regression-gate
//! thresholds, candidate-vs-baseline delta scoring, and task difficulty
//! metadata for deterministic SWE-bench-style evaluation runs.

use serde::{Deserialize, Serialize};

use crate::error::{Result, TelemetryReplayError};

/// Benchmark dataset category executed by the evaluation harness.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvalDatasetKind {
    #[default]
    SweBenchLite,
    RepoRefactor,
    BugFixRegression,
    ToolUseSafety,
    CustomSuite,
}

/// Complexity tier assigned to a benchmark task for stratified reporting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvalDifficulty {
    Easy,
    #[default]
    Medium,
    Hard,
    Principal,
}

/// Execution and regression-gate configuration for an evaluation suite run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvalRunConfig {
    pub suite_name: String,
    pub dataset: EvalDatasetKind,
    pub max_concurrent_replays: usize,
    pub fail_on_regression: bool,
    pub max_allowed_latency_regression_pct: f64,
    pub min_required_pass_rate: f64,
}

impl Default for EvalRunConfig {
    fn default() -> Self {
        Self {
            suite_name: "antigravity-nightly".to_owned(),
            dataset: EvalDatasetKind::SweBenchLite,
            max_concurrent_replays: 4,
            fail_on_regression: true,
            max_allowed_latency_regression_pct: 15.0,
            min_required_pass_rate: 0.85,
        }
    }
}

impl EvalRunConfig {
    /// Validates suite name, positive concurrency, and finite threshold percentages.
    pub fn validate(&self) -> Result<()> {
        if self.suite_name.trim().is_empty() {
            return Err(TelemetryReplayError::InvalidState(
                "eval suite_name must not be empty".to_owned(),
            ));
        }
        if self.max_concurrent_replays == 0 {
            return Err(TelemetryReplayError::InvalidState(
                "max_concurrent_replays must be greater than zero".to_owned(),
            ));
        }
        if !self.min_required_pass_rate.is_finite()
            || self.min_required_pass_rate < 0.0
            || self.min_required_pass_rate > 1.0
        {
            return Err(TelemetryReplayError::InvalidState(
                "min_required_pass_rate must be within [0.0, 1.0]".to_owned(),
            ));
        }
        if !self.max_allowed_latency_regression_pct.is_finite()
            || self.max_allowed_latency_regression_pct < 0.0
        {
            return Err(TelemetryReplayError::InvalidState(
                "max_allowed_latency_regression_pct must be finite and non-negative".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Descriptive classification metadata accompanying a benchmark task.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EvalTaskMetadata {
    pub task_id: String,
    pub difficulty: EvalDifficulty,
    pub tags: Vec<String>,
    pub expected_max_duration_ms: u64,
    pub target_crates: Vec<String>,
}

/// Pass/fail and performance delta for one task between baseline and candidate runs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BaselineDelta {
    pub task_id: String,
    pub baseline_passed: bool,
    pub candidate_passed: bool,
    pub frame_delta: isize,
    pub duration_delta_ms: i64,
}

impl BaselineDelta {
    /// Returns `true` if a previously passing task failed in the candidate run.
    #[must_use]
    pub const fn is_regression(&self) -> bool {
        self.baseline_passed && !self.candidate_passed
    }

    /// Returns `true` if a previously failing task passed in the candidate run.
    #[must_use]
    pub const fn is_improvement(&self) -> bool {
        !self.baseline_passed && self.candidate_passed
    }
}

/// Full release-gate comparison report contrasting two agent/model builds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SuiteComparisonReport {
    pub baseline_version: String,
    pub candidate_version: String,
    pub candidate_pass_rate: f64,
    pub pass_rate_delta: f64,
    pub regressions: Vec<BaselineDelta>,
    pub improvements: Vec<BaselineDelta>,
}

impl SuiteComparisonReport {
    /// Evaluates whether the candidate build satisfies all configured release gates.
    #[must_use]
    pub fn gate_passed(&self, config: &EvalRunConfig) -> bool {
        if config.fail_on_regression && !self.regressions.is_empty() {
            return false;
        }
        self.candidate_pass_rate >= config.min_required_pass_rate
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_run_config_and_release_gate_decisions() -> Result<()> {
        let cfg = EvalRunConfig::default();
        cfg.validate()?;

        let bad_cfg = EvalRunConfig {
            min_required_pass_rate: 1.2,
            ..EvalRunConfig::default()
        };
        assert!(bad_cfg.validate().is_err());

        let reg = BaselineDelta {
            task_id: "bug-101".to_owned(),
            baseline_passed: true,
            candidate_passed: false,
            frame_delta: 4,
            duration_delta_ms: 250,
        };
        assert!(reg.is_regression());
        assert!(!reg.is_improvement());

        let report = SuiteComparisonReport {
            baseline_version: "v0.9.0".to_owned(),
            candidate_version: "v0.9.1".to_owned(),
            candidate_pass_rate: 0.92,
            pass_rate_delta: 0.02,
            regressions: vec![reg],
            improvements: Vec::new(),
        };
        assert!(!report.gate_passed(&cfg));
        Ok(())
    }
}
