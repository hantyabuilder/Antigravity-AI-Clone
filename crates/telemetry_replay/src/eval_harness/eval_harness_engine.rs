//! SWE-bench-style deterministic evaluation harness scoring candidate [`TraceArchive`] runs.

use serde::{Deserialize, Serialize};
use tracing::info;

use crate::error::{Result, TelemetryReplayError};
use crate::recorder::recorder_engine::{TraceArchive, TraceEventKind};
use crate::replay::replay_engine::ReplayEngine;

/// Declarative pass/fail assertion evaluated against a benchmark replay trace.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EvalAssertion {
    /// Candidate trace must match baseline frames identically (ignoring timestamps).
    ExactReplayMatch,
    /// Candidate trace must contain no more than `max_frames` events.
    MaxFrameCount { max_frames: usize },
    /// Candidate trace must include at least one frame from `actor` with `kind`.
    ContainsActorEvent { actor: String, kind: TraceEventKind },
    /// Fraction of matched frames against baseline must be at least `min_ratio` in `[0.0, 1.0]`.
    MinMatchedRatio { min_ratio: f64 },
}

/// Single benchmark task paired with its baseline trace and verification assertions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalTask {
    pub id: String,
    pub description: String,
    pub baseline: TraceArchive,
    pub assertions: Vec<EvalAssertion>,
}

/// Outcome classification assigned to an executed [`EvalTask`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvalStatus {
    Passed,
    Failed,
}

/// Detailed failure diagnostic emitted for a single unsatisfied [`EvalAssertion`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AssertionFailure {
    pub assertion: String,
    pub detail: String,
}

/// Scored outcome for a single benchmark task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvalTaskResult {
    pub task_id: String,
    pub status: EvalStatus,
    pub matched_frames: usize,
    pub mismatch_count: usize,
    pub duration_ms: u64,
    pub failures: Vec<AssertionFailure>,
}

/// Suite-level metrics summarizing pass rate and regressions across all evaluated tasks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvalSuiteSummary {
    pub total_tasks: usize,
    pub passed_tasks: usize,
    pub failed_tasks: usize,
    pub pass_rate: f64,
    pub mean_duration_ms: f64,
    pub regressions: Vec<String>,
    pub results: Vec<EvalTaskResult>,
}

/// Evaluation runner scoring candidate trace outputs against registered benchmark suites.
#[derive(Debug, Default)]
pub struct EvalHarnessEngine {
    tasks: Vec<EvalTask>,
}

impl EvalHarnessEngine {
    /// Creates an empty benchmark evaluation harness.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a benchmark task, rejecting empty IDs or assertion sets.
    pub fn register_task(&mut self, task: EvalTask) -> Result<()> {
        if task.id.trim().is_empty() {
            return Err(TelemetryReplayError::InvalidState(
                "eval task id cannot be empty".to_owned(),
            ));
        }
        if task.assertions.is_empty() {
            return Err(TelemetryReplayError::InvalidState(format!(
                "eval task '{}' must define at least one assertion",
                task.id
            )));
        }
        self.tasks.push(task);
        Ok(())
    }

    /// Scores one candidate trace against its matching task specification.
    pub fn evaluate_task(
        &self,
        task_id: &str,
        candidate: &TraceArchive,
        duration_ms: u64,
    ) -> Result<EvalTaskResult> {
        let task = self
            .tasks
            .iter()
            .find(|t| t.id == task_id)
            .ok_or_else(|| {
                TelemetryReplayError::NotFound(format!("eval task '{task_id}' not registered"))
            })?;

        let replay = ReplayEngine::new(task.baseline.clone());
        let diff = replay.diff_against(candidate);
        let baseline_len = task.baseline.frames.len();
        let mut failures = Vec::new();

        for assertion in &task.assertions {
            match assertion {
                EvalAssertion::ExactReplayMatch => {
                    if !diff.is_exact_match() {
                        failures.push(AssertionFailure {
                            assertion: "ExactReplayMatch".to_owned(),
                            detail: format!("{} frame mismatches detected", diff.mismatches.len()),
                        });
                    }
                }
                EvalAssertion::MaxFrameCount { max_frames } => {
                    if candidate.frames.len() > *max_frames {
                        failures.push(AssertionFailure {
                            assertion: "MaxFrameCount".to_owned(),
                            detail: format!(
                                "observed {} frames, limit {max_frames}",
                                candidate.frames.len()
                            ),
                        });
                    }
                }
                EvalAssertion::ContainsActorEvent { actor, kind } => {
                    let found = candidate
                        .frames
                        .iter()
                        .any(|f| f.actor == *actor && f.kind == *kind);
                    if !found {
                        failures.push(AssertionFailure {
                            assertion: "ContainsActorEvent".to_owned(),
                            detail: format!("missing event {kind:?} from actor '{actor}'"),
                        });
                    }
                }
                EvalAssertion::MinMatchedRatio { min_ratio } => {
                    let ratio = if baseline_len == 0 {
                        if candidate.frames.is_empty() { 1.0 } else { 0.0 }
                    } else {
                        (diff.matched_frames as f64) / (baseline_len as f64)
                    };
                    if ratio < *min_ratio {
                        failures.push(AssertionFailure {
                            assertion: "MinMatchedRatio".to_owned(),
                            detail: format!("matched ratio {ratio:.3} below threshold {min_ratio:.3}"),
                        });
                    }
                }
            }
        }

        let status = if failures.is_empty() {
            EvalStatus::Passed
        } else {
            EvalStatus::Failed
        };

        Ok(EvalTaskResult {
            task_id: task.id.clone(),
            status,
            matched_frames: diff.matched_frames,
            mismatch_count: diff.mismatches.len(),
            duration_ms,
            failures,
        })
    }

    /// Evaluates a batch of `(task_id, candidate_archive, duration_ms)` entries into a suite summary.
    pub fn evaluate_suite(
        &self,
        runs: &[(&str, TraceArchive, u64)],
    ) -> Result<EvalSuiteSummary> {
        let mut results = Vec::with_capacity(runs.len());
        let mut passed_tasks = 0usize;
        let mut total_duration = 0u64;
        let mut regressions = Vec::new();

        for (task_id, candidate, duration_ms) in runs {
            let result = self.evaluate_task(task_id, candidate, *duration_ms)?;
            total_duration = total_duration.saturating_add(result.duration_ms);
            if result.status == EvalStatus::Passed {
                passed_tasks = passed_tasks.saturating_add(1);
            } else {
                regressions.push(result.task_id.clone());
            }
            results.push(result);
        }

        let total_tasks = results.len();
        let failed_tasks = total_tasks.saturating_sub(passed_tasks);
        let pass_rate = if total_tasks == 0 {
            0.0
        } else {
            (passed_tasks as f64) / (total_tasks as f64)
        };
        let mean_duration_ms = if total_tasks == 0 {
            0.0
        } else {
            (total_duration as f64) / (total_tasks as f64)
        };

        info!(
            target: "telemetry_replay",
            total_tasks,
            passed_tasks,
            pass_rate,
            "completed evaluation suite"
        );

        Ok(EvalSuiteSummary {
            total_tasks,
            passed_tasks,
            failed_tasks,
            pass_rate,
            mean_duration_ms,
            regressions,
            results,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recorder::recorder_engine::RecorderEngine;

    fn sample_archive(session: &str, actor: &str) -> Result<TraceArchive> {
        let mut rec = RecorderEngine::new(session, 3);
        rec.record(TraceEventKind::UserPrompt, "user", serde_json::json!({"q":"fix"}));
        rec.record(TraceEventKind::ToolCall, actor, serde_json::json!({"cmd":"cargo check"}));
        RecorderEngine::decode_zstd(&rec.encode_zstd()?)
    }

    #[test]
    fn scores_passing_and_regressing_tasks() -> Result<()> {
        let base_ok = sample_archive("t1", "coder")?;
        let base_fail = sample_archive("t2", "coder")?;
        let mut harness = EvalHarnessEngine::new();
        harness.register_task(EvalTask {
            id: "task-1".to_owned(),
            description: "Exact deterministic replay".to_owned(),
            baseline: base_ok.clone(),
            assertions: vec![
                EvalAssertion::ExactReplayMatch,
                EvalAssertion::MaxFrameCount { max_frames: 4 },
                EvalAssertion::ContainsActorEvent {
                    actor: "coder".to_owned(),
                    kind: TraceEventKind::ToolCall,
                },
            ],
        })?;
        harness.register_task(EvalTask {
            id: "task-2".to_owned(),
            description: "Detects actor regression".to_owned(),
            baseline: base_fail,
            assertions: vec![EvalAssertion::ExactReplayMatch],
        })?;

        let regressed = sample_archive("t2", "reviewer")?;
        let summary = harness.evaluate_suite(&[
            ("task-1", base_ok, 120),
            ("task-2", regressed, 80),
        ])?;

        assert_eq!(summary.total_tasks, 2);
        assert_eq!(summary.passed_tasks, 1);
        assert_eq!(summary.failed_tasks, 1);
        assert_eq!(summary.regressions, vec!["task-2".to_owned()]);
        assert!((summary.mean_duration_ms - 100.0).abs() < 1e-6);
        Ok(())
    }
}
