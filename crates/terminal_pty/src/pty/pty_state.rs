//! Module `terminal_pty::pty::pty_state`.
//!
//! Domain responsibility: live PTY process state tracking shell dimensions,
//! child PID, I/O byte watermarks, and terminal exit status.

use serde::{Deserialize, Serialize};

use crate::error::{Result, TerminalPtyError};
use crate::pty::pty_config::PtyConfig;
use crate::pty::pty_engine::{PtySessionState, PtySizeSpec};

/// Runtime bookkeeping state for one OS pseudoterminal session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyState {
    pub session_id: String,
    pub lifecycle: PtySessionState,
    pub size: PtySizeSpec,
    pub child_pid: Option<u32>,
    pub bytes_written: u64,
    pub bytes_read: u64,
}

impl PtyState {
    /// Initializes a `Starting` PTY state validated against `config`.
    pub fn new(session_id: impl Into<String>, config: &PtyConfig) -> Result<Self> {
        config.validate()?;
        let id = session_id.into();
        if id.trim().is_empty() {
            return Err(TerminalPtyError::InvalidState(
                "pty session_id must not be empty".to_owned(),
            ));
        }
        Ok(Self {
            session_id: id,
            lifecycle: PtySessionState::Starting,
            size: config.default_size,
            child_pid: None,
            bytes_written: 0,
            bytes_read: 0,
        })
    }

    /// Marks the PTY child process live with `pid`.
    pub fn mark_running(&mut self, pid: u32) -> Result<()> {
        if pid == 0 {
            return Err(TerminalPtyError::InvalidState(
                "pty child_pid must be non-zero".to_owned(),
            ));
        }
        self.child_pid = Some(pid);
        self.lifecycle = PtySessionState::Running;
        Ok(())
    }

    /// Records a resize if both dimensions fall within `config.limits`.
    pub fn resize(&mut self, config: &PtyConfig, cols: u16, rows: u16) -> Result<()> {
        if cols < config.limits.min_cols
            || cols > config.limits.max_cols
            || rows < config.limits.min_rows
            || rows > config.limits.max_rows
        {
            return Err(TerminalPtyError::InvalidState(
                "pty resize dimensions fall outside PtyLimitsConfig".to_owned(),
            ));
        }
        self.size.cols = cols;
        self.size.rows = rows;
        Ok(())
    }

    /// Transitions session to `Exited(code)`.
    pub fn mark_exited(&mut self, code: i32) {
        self.lifecycle = PtySessionState::Exited(code);
        self.child_pid = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_resize_bounds_and_tracks_exit_code() {
        let cfg = PtyConfig::default();
        let mut st = PtyState::new("term-1", &cfg).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            assert!(state.mark_running(9001).is_ok());
            assert!(state.resize(&cfg, 120, 40).is_ok());
            assert!(state.resize(&cfg, 2, 2).is_err());
            state.mark_exited(0);
            assert_eq!(state.lifecycle, PtySessionState::Exited(0));
        }
    }
}
