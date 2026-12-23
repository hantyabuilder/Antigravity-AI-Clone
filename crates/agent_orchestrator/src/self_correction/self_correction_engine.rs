//! Compiler diagnostic self-correction loop with oscillation detection.

use std::collections::HashSet;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};

/// Structured compiler or LSP diagnostic fed back into the repair prompt.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct CompilerDiagnostic {
    pub file_path: String,
    pub line: usize,
    pub column: usize,
    pub code: Option<String>,
    pub message: String,
}

/// Decision returned after evaluating a new batch of diagnostics.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RepairDecision {
    /// Zero diagnostics remain; the edit is verified clean.
    Converged,
    /// Issue another repair attempt using the generated targeted prompt.
    Retry { attempt: usize, prompt: String },
    /// Halt because the exact same diagnostic signature repeated without progress.
    AbortedOscillation { repeated_signature: String },
    /// Halt because the retry budget is exhausted.
    ExhaustedBudget { remaining_errors: usize },
}

/// Configuration limiting self-correction iterations and prompt size.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelfCorrectionConfig {
    pub max_attempts: usize,
    pub max_diagnostics_in_prompt: usize,
}

impl Default for SelfCorrectionConfig {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            max_diagnostics_in_prompt: 12,
        }
    }
}

/// Stateful controller guiding coder sub-agents through diagnostic repair cycles.
#[derive(Debug, Clone)]
pub struct SelfCorrectionEngine {
    config: SelfCorrectionConfig,
    attempts_used: usize,
    seen_signatures: HashSet<String>,
}

impl SelfCorrectionEngine {
    /// Creates a new self-correction loop controller.
    pub fn new(config: SelfCorrectionConfig) -> Result<Self> {
        if config.max_attempts == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "self-correction max_attempts must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            config,
            attempts_used: 0,
            seen_signatures: HashSet::new(),
        })
    }

    /// Evaluates compiler output after an edit and returns the next repair action.
    #[must_use]
    pub fn evaluate(&mut self, diagnostics: &[CompilerDiagnostic]) -> RepairDecision {
        if diagnostics.is_empty() {
            return RepairDecision::Converged;
        }

        let signature = compute_signature(diagnostics);
        if !self.seen_signatures.insert(signature.clone()) {
            return RepairDecision::AbortedOscillation {
                repeated_signature: signature,
            };
        }

        if self.attempts_used >= self.config.max_attempts {
            return RepairDecision::ExhaustedBudget {
                remaining_errors: diagnostics.len(),
            };
        }

        self.attempts_used = self.attempts_used.saturating_add(1);
        let prompt = self.format_repair_prompt(diagnostics, self.attempts_used);
        RepairDecision::Retry {
            attempt: self.attempts_used,
            prompt,
        }
    }

    /// Formats a concise, bounded repair prompt listing prioritized diagnostics.
    #[must_use]
    pub fn format_repair_prompt(&self, diagnostics: &[CompilerDiagnostic], attempt: usize) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "Repair attempt {attempt}/{}: fix the following compiler diagnostics without introducing unrelated edits.",
            self.config.max_attempts
        );
        let limit = self.config.max_diagnostics_in_prompt.max(1);
        for diag in diagnostics.iter().take(limit) {
            let code_label = diag.code.as_deref().unwrap_or("ERR");
            let _ = writeln!(
                out,
                "- [{code_label}] {}:{}:{} — {}",
                diag.file_path, diag.line, diag.column, diag.message
            );
        }
        if diagnostics.len() > limit {
            let _ = writeln!(
                out,
                "...and {} additional diagnostic(s) omitted for budget.",
                diagnostics.len() - limit
            );
        }
        out
    }

    /// Number of retry prompts emitted so far.
    #[must_use]
    pub fn attempts_used(&self) -> usize {
        self.attempts_used
    }
}

fn compute_signature(diagnostics: &[CompilerDiagnostic]) -> String {
    let mut keys: Vec<String> = diagnostics
        .iter()
        .map(|d| format!("{}:{}:{}", d.file_path, d.line, d.code.as_deref().unwrap_or("ERR")))
        .collect();
    keys.sort_unstable();
    keys.join("|")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diag(line: usize, code: &str, msg: &str) -> CompilerDiagnostic {
        CompilerDiagnostic {
            file_path: "src/lib.rs".to_owned(),
            line,
            column: 4,
            code: Some(code.to_owned()),
            message: msg.to_owned(),
        }
    }

    #[test]
    fn retries_converges_and_detects_oscillation() -> Result<()> {
        let mut loop_ctrl = SelfCorrectionEngine::new(SelfCorrectionConfig::default())?;
        let d1 = vec![diag(10, "E0308", "mismatched types")];
        assert!(matches!(loop_ctrl.evaluate(&d1), RepairDecision::Retry { attempt: 1, .. }));
        assert!(matches!(loop_ctrl.evaluate(&d1), RepairDecision::AbortedOscillation { .. }));
        assert_eq!(loop_ctrl.evaluate(&[]), RepairDecision::Converged);
        Ok(())
    }
}
