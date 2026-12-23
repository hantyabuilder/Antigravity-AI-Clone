//! Module `agent_orchestrator::coder::coder_types`.
//!
//! Domain responsibility: code-edit intent descriptors, scoped file patch plans,
//! edit verification checks, and specialist coder step outputs with atomic
//! rollback guardrails.

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};

/// Kind of filesystem mutation authored by the Coder specialist agent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FilePatchKind {
    CreateNew,
    SurgicalReplace,
    AppendSection,
    DeleteFile,
}

/// Single deterministic edit unit targeting one workspace file path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEditOperation {
    pub file_path: String,
    pub kind: FilePatchKind,
    pub start_line: Option<usize>,
    pub end_line: Option<usize>,
    pub old_hash_hex: Option<String>,
    pub new_content: String,
    pub rationale: String,
}

impl FileEditOperation {
    /// Validates relative workspace path safety and non-inverted line ranges.
    pub fn validate(&self) -> Result<()> {
        if self.file_path.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "file edit path cannot be empty".to_owned(),
            ));
        }
        if self.file_path.contains("..") {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "file edit path '{}' must not contain parent traversal",
                self.file_path
            )));
        }
        if let Some(start) = self.start_line {
            if start == 0 {
                return Err(AgentOrchestratorError::InvalidState(
                    "file edit start_line is 1-based and must be >= 1".to_owned(),
                ));
            }
            if let Some(end) = self.end_line {
                if end < start {
                    return Err(AgentOrchestratorError::InvalidState(format!(
                        "file edit line range {start}..={end} is inverted"
                    )));
                }
            }
        }
        Ok(())
    }
}

/// Bounded constraints enforced during a single Coder execution turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderBudget {
    pub max_files_per_turn: usize,
    pub max_lines_changed: usize,
    pub require_compile_verify: bool,
    pub forbid_placeholders: bool,
}

impl Default for CoderBudget {
    fn default() -> Self {
        Self {
            max_files_per_turn: 8,
            max_lines_changed: 2_500,
            require_compile_verify: true,
            forbid_placeholders: true,
        }
    }
}

/// Verification command result captured immediately after applying Coder edits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderVerifyOutcome {
    pub command: String,
    pub exit_code: i32,
    pub diagnostics_count: usize,
    pub duration_ms: u64,
}

impl CoderVerifyOutcome {
    /// Returns `true` when the verification process exited `0` with zero diagnostics.
    #[must_use]
    pub const fn is_clean_pass(&self) -> bool {
        self.exit_code == 0 && self.diagnostics_count == 0
    }
}

/// Structured output payload emitted when a Coder sub-task completes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CoderTurnArtifact {
    pub task_id: String,
    pub edits: Vec<FileEditOperation>,
    pub verify_outcomes: Vec<CoderVerifyOutcome>,
    pub summary: String,
}

impl CoderTurnArtifact {
    /// Validates all edit operations and enforces `CoderBudget::max_files_per_turn`.
    pub fn validate(&self, budget: CoderBudget) -> Result<()> {
        if self.edits.len() > budget.max_files_per_turn {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "coder turn modified {} files, exceeding max {}",
                self.edits.len(),
                budget.max_files_per_turn
            )));
        }
        for edit in &self.edits {
            edit.validate()?;
        }
        if budget.require_compile_verify && !self.verify_outcomes.iter().any(CoderVerifyOutcome::is_clean_pass) {
            return Err(AgentOrchestratorError::InvalidState(
                "coder turn requires at least one clean compile verification pass".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_coder_turn_edits_and_clean_verify_gate() -> Result<()> {
        let artifact = CoderTurnArtifact {
            task_id: "coder-56".to_owned(),
            edits: vec![FileEditOperation {
                file_path: "crates/agent_orchestrator/src/coder/coder_types.rs".to_owned(),
                kind: FilePatchKind::CreateNew,
                start_line: Some(1),
                end_line: Some(100),
                old_hash_hex: None,
                new_content: "pub struct Example;".to_owned(),
                rationale: "Add coder schema".to_owned(),
            }],
            verify_outcomes: vec![CoderVerifyOutcome {
                command: "cargo check -p agent_orchestrator".to_owned(),
                exit_code: 0,
                diagnostics_count: 0,
                duration_ms: 420,
            }],
            summary: "Implemented coder schema".to_owned(),
        };
        artifact.validate(CoderBudget::default())?;

        let traversal = FileEditOperation {
            file_path: "../secrets.txt".to_owned(),
            ..artifact.edits[0].clone()
        };
        assert!(traversal.validate().is_err());
        Ok(())
    }
}
