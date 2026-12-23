//! Module `agent_orchestrator::self_correction::self_correction_types`.
//!
//! Domain responsibility: strongly typed compiler/test repair telemetry,
//! deterministic error fingerprinting, convergence trend classification, and
//! bounded correction session summaries.

use crate::error::{AgentOrchestratorError, Result};
use crate::self_correction::self_correction_engine::CompilerDiagnostic;
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Phase of verification from which diagnostics originated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerificationStage {
    CargoCheck,
    ClippyLint,
    UnitTestSuite,
    IntegrationCheck,
}

/// Convergence trajectory observed across consecutive self-correction attempts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConvergenceTrend {
    Converged,
    Improving,
    Stalled,
    Regressing,
    Oscillating,
}

/// Stable 64-bit fingerprint over sorted compiler diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct DiagnosticFingerprint {
    pub hash: u64,
    pub diagnostic_count: usize,
}

impl DiagnosticFingerprint {
    /// Computes an order-independent deterministic FNV-1a fingerprint.
    #[must_use]
    pub fn from_diagnostics(diagnostics: &[CompilerDiagnostic]) -> Self {
        let mut keys: Vec<String> = diagnostics
            .iter()
            .map(|d| {
                format!(
                    "{}:{}:{}:{}:{}",
                    d.file_path,
                    d.line,
                    d.column,
                    d.code.as_deref().unwrap_or(""),
                    d.message
                )
            })
            .collect();
        keys.sort_unstable();

        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for key in &keys {
            for &b in key.as_bytes() {
                hash ^= u64::from(b);
                hash = hash.wrapping_mul(0x0100_0000_01b3);
            }
            hash ^= 0xff;
            hash = hash.wrapping_mul(0x0100_0000_01b3);
        }

        Self {
            hash,
            diagnostic_count: diagnostics.len(),
        }
    }
}

/// Telemetry record captured for one attempt inside a repair loop.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepairAttemptRecord {
    pub attempt_index: usize,
    pub stage: VerificationStage,
    pub fingerprint: DiagnosticFingerprint,
    pub resolved_since_prev: usize,
    pub remaining_errors: usize,
}

/// Aggregated history and trend analyzer for an agent self-correction loop.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrectionSessionTracker {
    pub task_id: String,
    pub max_attempts: usize,
    pub attempts: Vec<RepairAttemptRecord>,
}

impl CorrectionSessionTracker {
    /// Creates a tracker for `task_id` capped at `max_attempts`.
    pub fn new(task_id: impl Into<String>, max_attempts: usize) -> Result<Self> {
        let task_id = task_id.into();
        if task_id.trim().is_empty() || max_attempts == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "task_id must be non-empty and max_attempts > 0".to_owned(),
            ));
        }
        Ok(Self {
            task_id,
            max_attempts,
            attempts: Vec::new(),
        })
    }

    /// Appends a verification pass and classifies the resulting [`ConvergenceTrend`].
    pub fn record_pass(
        &mut self,
        stage: VerificationStage,
        diagnostics: &[CompilerDiagnostic],
    ) -> ConvergenceTrend {
        let fingerprint = DiagnosticFingerprint::from_diagnostics(diagnostics);
        let remaining = diagnostics.len();
        let prev_count = self.attempts.last().map_or(remaining, |a| a.remaining_errors);
        let resolved_since_prev = prev_count.saturating_sub(remaining);

        let repeated = self
            .attempts
            .iter()
            .any(|prior| prior.fingerprint.hash == fingerprint.hash);

        let trend = if remaining == 0 {
            ConvergenceTrend::Converged
        } else if repeated {
            ConvergenceTrend::Oscillating
        } else if self.attempts.is_empty() || remaining < prev_count {
            ConvergenceTrend::Improving
        } else if remaining == prev_count {
            ConvergenceTrend::Stalled
        } else {
            ConvergenceTrend::Regressing
        };

        let attempt_index = self.attempts.len().saturating_add(1);
        self.attempts.push(RepairAttemptRecord {
            attempt_index,
            stage,
            fingerprint,
            resolved_since_prev,
            remaining_errors: remaining,
        });

        debug!(
            target: "agent_orchestrator",
            task_id = %self.task_id,
            attempt = attempt_index,
            remaining,
            ?trend,
            "recorded self-correction verification pass"
        );
        trend
    }

    /// Returns `true` when remaining repair budget has been exhausted.
    #[must_use]
    pub fn is_budget_exhausted(&self) -> bool {
        self.attempts.len() >= self.max_attempts
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn err(file: &str, line: usize, msg: &str) -> CompilerDiagnostic {
        CompilerDiagnostic {
            file_path: file.to_owned(),
            line,
            column: 1,
            code: Some("E0308".to_owned()),
            message: msg.to_owned(),
        }
    }

    #[test]
    fn tracks_improvement_oscillation_and_convergence() -> Result<()> {
        let mut tracker = CorrectionSessionTracker::new("task-42", 4)?;
        let d1 = err("src/lib.rs", 10, "expected usize");
        let d2 = err("src/lib.rs", 20, "missing field");

        assert_eq!(
            tracker.record_pass(VerificationStage::CargoCheck, &[d1.clone(), d2.clone()]),
            ConvergenceTrend::Improving
        );
        assert_eq!(
            tracker.record_pass(VerificationStage::CargoCheck, &[d1.clone()]),
            ConvergenceTrend::Improving
        );
        // Repeating the exact same error set is caught as oscillation.
        assert_eq!(
            tracker.record_pass(VerificationStage::CargoCheck, &[d1]),
            ConvergenceTrend::Oscillating
        );
        assert_eq!(
            tracker.record_pass(VerificationStage::CargoCheck, &[]),
            ConvergenceTrend::Converged
        );
        assert!(tracker.is_budget_exhausted());
        Ok(())
    }

    #[test]
    fn rejects_empty_task_id_or_zero_attempts() {
        assert!(CorrectionSessionTracker::new(" ", 3).is_err());
        assert!(CorrectionSessionTracker::new("t1", 0).is_err());
    }
}
