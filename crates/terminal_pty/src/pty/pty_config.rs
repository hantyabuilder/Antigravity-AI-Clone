//! Module `terminal_pty::pty::pty_config`.
//!
//! Domain responsibility: child shell startup specifications, PTY dimension
//! clamping policies, read buffer sizes, and hang-detection thresholds.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{Result, TerminalPtyError};
use crate::pty::pty_types::PtyLimitsConfig;

/// Runtime configuration initializing an OS pseudo-terminal session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PtyConfig {
    pub default_shell: String,
    pub term_env: String,
    pub limits: PtyLimitsConfig,
    pub read_chunk_bytes: usize,
    pub clean_env_passthrough: BTreeMap<String, String>,
    pub close_on_eof: bool,
}

impl Default for PtyConfig {
    fn default() -> Self {
        Self {
            default_shell: "/bin/sh".to_owned(),
            term_env: "xterm-256color".to_owned(),
            limits: PtyLimitsConfig::default(),
            read_chunk_bytes: 16 * 1024,
            clean_env_passthrough: BTreeMap::new(),
            close_on_eof: true,
        }
    }
}

impl PtyConfig {
    /// Validates shell executable, TERM value, chunk sizing, and nested PTY limits.
    pub fn validate(&self) -> Result<()> {
        if self.default_shell.trim().is_empty() || self.term_env.trim().is_empty() {
            return Err(TerminalPtyError::InvalidState(
                "PTY default_shell and term_env cannot be empty".to_owned(),
            ));
        }
        if self.read_chunk_bytes < 512 {
            return Err(TerminalPtyError::InvalidState(
                "PTY read_chunk_bytes must be >= 512".to_owned(),
            ));
        }
        self.limits.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_pty_config_and_limits() -> Result<()> {
        PtyConfig::default().validate()?;
        let empty_shell = PtyConfig {
            default_shell: " ".to_owned(),
            ..PtyConfig::default()
        };
        assert!(empty_shell.validate().is_err());
        Ok(())
    }
}
