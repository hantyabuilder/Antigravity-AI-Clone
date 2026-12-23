//! Module `terminal_pty::pty::pty_types`.
//!
//! Domain responsibility: PTY scrollback retention policies, signal dispatch
//! descriptors, and exit classification metadata for [`crate::pty::pty_engine`].

use serde::{Deserialize, Serialize};

use crate::error::{Result, TerminalPtyError};
use crate::pty::pty_engine::{PtySessionState, PtySizeSpec};

/// Portable signal request sent to an active PTY child process group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PtySignal {
    Interrupt,
    Terminate,
    Kill,
    WindowResize,
}

/// Bounds controlling PTY viewport dimensions and scrollback memory caps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyLimitsConfig {
    pub min_cols: u16,
    pub max_cols: u16,
    pub min_rows: u16,
    pub max_rows: u16,
    pub max_scrollback_lines: usize,
    pub idle_hang_timeout_secs: u64,
}

impl Default for PtyLimitsConfig {
    fn default() -> Self {
        Self {
            min_cols: 10,
            max_cols: 500,
            min_rows: 2,
            max_rows: 200,
            max_scrollback_lines: 10_000,
            idle_hang_timeout_secs: 600,
        }
    }
}

impl PtyLimitsConfig {
    /// Clamps a requested terminal viewport size into safe OS ioctl bounds.
    #[must_use]
    pub fn clamp_size(&self, requested: PtySizeSpec) -> PtySizeSpec {
        PtySizeSpec {
            cols: requested.cols.clamp(self.min_cols, self.max_cols),
            rows: requested.rows.clamp(self.min_rows, self.max_rows),
            pixel_width: requested.pixel_width,
            pixel_height: requested.pixel_height,
        }
    }

    /// Validates PTY limit ranges.
    pub fn validate(&self) -> Result<()> {
        if self.min_cols == 0 || self.min_cols > self.max_cols {
            return Err(TerminalPtyError::InvalidState(
                "invalid PTY column bounds".to_owned(),
            ));
        }
        if self.min_rows == 0 || self.min_rows > self.max_rows {
            return Err(TerminalPtyError::InvalidState(
                "invalid PTY row bounds".to_owned(),
            ));
        }
        if self.max_scrollback_lines == 0 {
            return Err(TerminalPtyError::InvalidState(
                "max_scrollback_lines must be positive".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Summary snapshot of a PTY session's health and process status.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtySessionSummary {
    pub session_id: String,
    pub state: PtySessionState,
    pub current_size: PtySizeSpec,
    pub bytes_emitted: u64,
    pub command_count: u64,
}

impl PtySessionSummary {
    /// Returns `true` when the backing child process is still running.
    #[must_use]
    pub const fn is_alive(&self) -> bool {
        matches!(self.state, PtySessionState::Created | PtySessionState::Running)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_pty_viewport_and_reports_alive_state() -> Result<()> {
        let limits = PtyLimitsConfig::default();
        limits.validate()?;
        let clamped = limits.clamp_size(PtySizeSpec {
            cols: 2,
            rows: 999,
            pixel_width: 0,
            pixel_height: 0,
        });
        assert_eq!(clamped.cols, 10);
        assert_eq!(clamped.rows, 200);

        let summary = PtySessionSummary {
            session_id: "pty-1".to_owned(),
            state: PtySessionState::Running,
            current_size: clamped,
            bytes_emitted: 4096,
            command_count: 3,
        };
        assert!(summary.is_alive());
        Ok(())
    }
}
