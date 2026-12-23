//! Module `telemetry_replay::eval_harness::eval_harness_config`.
//!
//! Domain responsibility: deterministic SWE-bench/regression evaluation configuration,
//! pass@k thresholds, per-task timeouts, artifact output directories, and CI gate presets.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{Result, TelemetryReplayError};
use crate::eval_harness::eval_harness_types::{EvalDatasetKind, EvalRunConfig};

/// Detailed harness execution profile pairing [`EvalRunConfig`] with determinism & output settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvalHarnessConfig {
    pub run: EvalRunConfig,
    pub output_report_dir: PathBuf,
    pub deterministic_seed: u64,
    pub per_task_timeout_secs: u64,
    pub pass_at_k: u8,
    pub record_traces_on_failure_only: bool,
}

impl Default for EvalHarnessConfig {
    fn default() -> Self {
        Self {
            run: EvalRunConfig::default(),
            output_report_dir: PathBuf::from(".antigravity/evals"),
            deterministic_seed: 0xA171_C0DE,
            per_task_timeout_secs: 180,
            pass_at_k: 1,
            record_traces_on_failure_only: false,
        }
    }
}

impl EvalHarnessConfig {
    /// Strict deterministic CI preset for regression verification gates.
    #[must_use]
    pub fn ci_regression_gate(suite_name: impl Into<String>) -> Self {
        Self {
            run: EvalRunConfig {
                suite_name: suite_name.into(),
                dataset: EvalDatasetKind::BugFixRegression,
                max_concurrent_replays: 4,
                fail_on_regression: true,
                max_allowed_latency_regression_pct: 10.0,
                min_required_pass_rate: 0.95,
            },
            ..Self::default()
        }
    }

    /// Validates embedded [`EvalRunConfig`], output paths, pass@k range, and task timeouts.
    pub fn validate(&self) -> Result<()> {
        self.run.validate()?;
        if self.output_report_dir.as_os_str().is_empty() {
            return Err(TelemetryReplayError::InvalidState(
                "eval output_report_dir cannot be empty".to_owned(),
            ));
        }
        if self.per_task_timeout_secs < 5 {
            return Err(TelemetryReplayError::InvalidState(
                "per_task_timeout_secs must be at least 5 seconds".to_owned(),
            ));
        }
        if self.pass_at_k == 0 || self.pass_at_k > 10 {
            return Err(TelemetryReplayError::InvalidState(
                "eval pass_at_k must be within 1..=10".to_owned(),
            ));
        }
        debug!(
            target: "telemetry_replay",
            suite = %self.run.suite_name,
            pass_at_k = self.pass_at_k,
            "validated EvalHarnessConfig"
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_default_and_ci_regression_harness_configs() -> Result<()> {
        EvalHarnessConfig::default().validate()?;
        let ci = EvalHarnessConfig::ci_regression_gate("pr-gate");
        ci.validate()?;

        let mut bad = ci;
        bad.pass_at_k = 0;
        assert!(bad.validate().is_err());
        Ok(())
    }
}
