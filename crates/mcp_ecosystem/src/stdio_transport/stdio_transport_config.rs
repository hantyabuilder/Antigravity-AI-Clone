//! Module `mcp_ecosystem::stdio_transport::stdio_transport_config`.
//!
//! Domain responsibility: line-delimited JSON-RPC frame size caps, subprocess
//! startup/drain timeouts, crash restart backoff, and stderr capture limits
//! for MCP `stdio` transports.

use serde::{Deserialize, Serialize};

use crate::error::{McpEcosystemError, Result};

/// Configuration governing spawned local MCP `stdio` server subprocesses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StdioTransportConfig {
    pub max_line_bytes: usize,
    pub startup_timeout_ms: u64,
    pub shutdown_grace_ms: u64,
    pub max_restarts: u32,
    pub restart_backoff_ms: u64,
    pub max_stderr_lines: usize,
}

impl Default for StdioTransportConfig {
    fn default() -> Self {
        Self {
            max_line_bytes: 16 * 1024 * 1024,
            startup_timeout_ms: 10_000,
            shutdown_grace_ms: 2_000,
            max_restarts: 3,
            restart_backoff_ms: 500,
            max_stderr_lines: 256,
        }
    }
}

impl StdioTransportConfig {
    /// Validates positive framing caps, timeouts, and stderr ring limits.
    pub fn validate(&self) -> Result<()> {
        if self.max_line_bytes < 1024 || self.max_stderr_lines == 0 {
            return Err(McpEcosystemError::InvalidState(
                "MCP stdio max_line_bytes (>=1024) and max_stderr_lines (>0) invalid".to_owned(),
            ));
        }
        if self.startup_timeout_ms < 250 || self.shutdown_grace_ms == 0 || self.restart_backoff_ms == 0 {
            return Err(McpEcosystemError::InvalidState(
                "MCP stdio timeouts and backoff must be positive (startup >= 250ms)".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_stdio_transport_config() -> Result<()> {
        StdioTransportConfig::default().validate()?;
        let bad = StdioTransportConfig {
            startup_timeout_ms: 50,
            ..StdioTransportConfig::default()
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
