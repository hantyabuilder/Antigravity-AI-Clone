//! Module `mcp_ecosystem::stdio_transport::stdio_transport_types`.
//!
//! Domain responsibility: subprocess spawn descriptor, pipe framing metrics,
//! handshake capability expectations, and exit diagnostics for MCP `stdio` transports.

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::error::{McpEcosystemError, Result};

/// Lifecycle phase of a local MCP `stdio` server subprocess.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum StdioProcessState {
    #[default]
    Stopped,
    Starting,
    Initialized,
    Draining,
    Crashed { exit_code: Option<i32> },
}

/// Spawn specification configuring how an MCP subprocess is started over stdin/stdout pipes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StdioServerLaunchSpec {
    pub server_id: String,
    pub command: String,
    pub args: Vec<String>,
    pub working_dir: Option<PathBuf>,
    pub env_overrides: BTreeMap<String, String>,
    pub startup_timeout_ms: u64,
    pub restart_on_crash: bool,
}

impl StdioServerLaunchSpec {
    /// Validates executable name, server ID, and startup timeout constraints.
    pub fn validate(&self) -> Result<()> {
        if self.server_id.trim().is_empty() || self.command.trim().is_empty() {
            return Err(McpEcosystemError::InvalidState(
                "MCP stdio server_id and command must not be empty".to_owned(),
            ));
        }
        if self.startup_timeout_ms < 250 {
            return Err(McpEcosystemError::InvalidState(
                "MCP stdio startup_timeout_ms must be at least 250ms".to_owned(),
            ));
        }
        for arg in &self.args {
            if arg.contains('\0') {
                return Err(McpEcosystemError::Protocol(
                    "MCP stdio argument contains forbidden NUL byte".to_owned(),
                ));
            }
        }
        Ok(())
    }
}

/// Byte/frame counters tracked for an active `stdio` transport stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct StdioFramingMetrics {
    pub frames_sent: u64,
    pub frames_received: u64,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub parse_errors: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_stdio_launch_spec_and_rejects_nul_args() -> Result<()> {
        let mut spec = StdioServerLaunchSpec {
            server_id: "rust-analyzer-mcp".to_owned(),
            command: "npx".to_owned(),
            args: vec!["-y".to_owned(), "@modelcontextprotocol/server-git".to_owned()],
            working_dir: None,
            env_overrides: BTreeMap::new(),
            startup_timeout_ms: 5_000,
            restart_on_crash: true,
        };
        spec.validate()?;

        spec.args.push("bad\0arg".to_owned());
        assert!(spec.validate().is_err());
        Ok(())
    }
}
