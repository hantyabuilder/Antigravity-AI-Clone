//! Module `terminal_pty::osc133::osc133_types`.
//!
//! Domain responsibility: shell dialect detection, POSIX signal & exit-code
//! classification, OSC 133/633 shell properties, bounded parser limits, and
//! per-block timing/output metadata.

use serde::{Deserialize, Serialize};

use crate::error::{Result, TerminalPtyError};

/// Interactive shell flavor emitting OSC 133 / FinalTerm integration sequences.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShellDialect {
    Bash,
    Zsh,
    Fish,
    PowerShell,
    NuShell,
    #[default]
    Unknown,
}

/// High-level execution outcome decoded from `133;D[;exit_code]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandOutcome {
    Running,
    Succeeded,
    Failed { exit_code: i32 },
    Signaled { signal: i32 },
    Interrupted,
}

impl CommandOutcome {
    /// Classifies an optional POSIX process exit code into a structured [`CommandOutcome`].
    #[must_use]
    pub const fn from_exit_code(exit_code: Option<i32>) -> Self {
        match exit_code {
            None => Self::Running,
            Some(0) => Self::Succeeded,
            Some(130) => Self::Interrupted,
            Some(code) if code > 128 && code <= 192 => Self::Signaled { signal: code - 128 },
            Some(code) => Self::Failed { exit_code: code },
        }
    }

    /// Returns `true` if the command completed with exit status `0`.
    #[must_use]
    pub const fn is_success(self) -> bool {
        matches!(self, Self::Succeeded)
    }
}

/// Optional `key=value` metadata payload carried in extended OSC 133/633 markers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Osc133Property {
    pub key: String,
    pub value: String,
}

/// Resource bounds protecting the terminal parser from runaway escape sequences or logs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Osc133StreamLimits {
    pub max_pending_bytes: usize,
    pub max_retained_blocks: usize,
    pub max_output_bytes_per_block: usize,
}

impl Default for Osc133StreamLimits {
    fn default() -> Self {
        Self {
            max_pending_bytes: 64 * 1024,
            max_retained_blocks: 512,
            max_output_bytes_per_block: 2 * 1024 * 1024,
        }
    }
}

impl Osc133StreamLimits {
    /// Validates non-zero stream and block capacity bounds.
    pub fn validate(&self) -> Result<()> {
        if self.max_pending_bytes == 0
            || self.max_retained_blocks == 0
            || self.max_output_bytes_per_block == 0
        {
            return Err(TerminalPtyError::InvalidState(
                "OSC 133 stream limits must all be greater than zero".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Execution telemetry attached to a tracked shell command block.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandBlockMetadata {
    pub block_id: u64,
    pub shell: ShellDialect,
    pub cwd: Option<String>,
    pub started_at_ms: u64,
    pub finished_at_ms: Option<u64>,
    pub output_bytes: usize,
    pub output_lines: usize,
    pub outcome: CommandOutcome,
    pub truncated: bool,
    pub properties: Vec<Osc133Property>,
}

impl CommandBlockMetadata {
    /// Elapsed wall-clock execution time in milliseconds once finished.
    #[must_use]
    pub fn duration_ms(&self) -> Option<u64> {
        self.finished_at_ms
            .map(|end| end.saturating_sub(self.started_at_ms))
    }
}

/// Diagnostic stream event produced by OSC 133 framing/state transitions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Osc133ParseEvent {
    BlockStarted { block_id: u64, cwd: Option<String> },
    BlockCompleted { block_id: u64, outcome: CommandOutcome },
    OutputTruncated { block_id: u64, limit_bytes: usize },
    SequenceDroppedMalformed { raw_len: usize },
}

/// Aggregate session state exposed to Mission Control terminal pills and agents.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ShellSessionSummary {
    pub shell: ShellDialect,
    pub total_blocks: usize,
    pub failed_blocks: usize,
    pub active_block_id: Option<u64>,
    pub last_cwd: Option<String>,
    pub last_exit_code: Option<i32>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_posix_exit_codes_and_signals() {
        assert_eq!(CommandOutcome::from_exit_code(None), CommandOutcome::Running);
        assert_eq!(
            CommandOutcome::from_exit_code(Some(0)),
            CommandOutcome::Succeeded
        );
        assert_eq!(
            CommandOutcome::from_exit_code(Some(130)),
            CommandOutcome::Interrupted
        );
        assert_eq!(
            CommandOutcome::from_exit_code(Some(137)),
            CommandOutcome::Signaled { signal: 9 }
        );
        assert_eq!(
            CommandOutcome::from_exit_code(Some(2)),
            CommandOutcome::Failed { exit_code: 2 }
        );
    }

    #[test]
    fn validates_limits_and_computes_duration() -> Result<()> {
        Osc133StreamLimits::default().validate()?;
        let bad = Osc133StreamLimits {
            max_pending_bytes: 0,
            ..Osc133StreamLimits::default()
        };
        assert!(bad.validate().is_err());

        let meta = CommandBlockMetadata {
            block_id: 7,
            shell: ShellDialect::Zsh,
            cwd: Some("/workspace/antigravity".to_owned()),
            started_at_ms: 10_000,
            finished_at_ms: Some(12_450),
            output_bytes: 512,
            output_lines: 18,
            outcome: CommandOutcome::Succeeded,
            truncated: false,
            properties: vec![Osc133Property {
                key: "aid".to_owned(),
                value: "task-42".to_owned(),
            }],
        };
        assert_eq!(meta.duration_ms(), Some(2_450));
        assert!(meta.outcome.is_success());
        Ok(())
    }
}
