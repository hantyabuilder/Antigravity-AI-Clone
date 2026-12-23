//! Module `mcp_ecosystem::host::host_types`.
//!
//! Domain responsibility: canonical MCP Host domain types covering server
//! health, transport descriptors, namespaced tool/resource/prompt metadata,
//! and host status snapshots.

use crate::error::{McpEcosystemError, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Wire transport used to communicate with an MCP server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum McpTransportKind {
    Stdio,
    HttpSse,
}

/// Runtime health classification maintained by the MCP host supervisor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServerHealth {
    Disconnected,
    Connecting,
    Healthy,
    Degraded,
    Quarantined,
}

impl ServerHealth {
    /// Returns true if the server may currently accept tool invocations.
    #[must_use]
    pub fn accepts_calls(self) -> bool {
        matches!(self, Self::Healthy | Self::Degraded)
    }
}

/// Descriptor for a registered MCP server managed by the host.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpServerSpec {
    pub server_id: String,
    pub display_name: String,
    pub transport: McpTransportKind,
    pub health: ServerHealth,
    pub protocol_version: String,
    pub read_only: bool,
}

/// Sanitized MCP tool descriptor exposed to the agent orchestrator.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct McpToolSpec {
    pub server_id: String,
    pub raw_name: String,
    pub qualified_name: String,
    pub description: String,
    pub input_schema: Value,
    pub requires_approval: bool,
}

impl McpToolSpec {
    /// Constructs a namespaced tool spec (`<server_id>::<raw_name>`).
    pub fn new(
        server_id: impl Into<String>,
        raw_name: impl Into<String>,
        description: impl Into<String>,
        input_schema: Value,
        requires_approval: bool,
    ) -> Result<Self> {
        let server = server_id.into();
        let raw = raw_name.into();
        if server.trim().is_empty() || raw.trim().is_empty() {
            return Err(McpEcosystemError::InvalidState(
                "MCP tool server_id and raw_name must not be empty".to_owned(),
            ));
        }
        let qualified_name = format!("{server}::{raw}");
        Ok(Self {
            server_id: server,
            raw_name: raw,
            qualified_name,
            description: description.into(),
            input_schema,
            requires_approval,
        })
    }
}

/// Resource advertised by an MCP server (`resources/list`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpResourceSpec {
    pub server_id: String,
    pub uri: String,
    pub name: String,
    pub mime_type: Option<String>,
}

/// Prompt template advertised by an MCP server (`prompts/list`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpPromptSpec {
    pub server_id: String,
    pub name: String,
    pub description: String,
    pub arguments: Vec<String>,
}

/// Point-in-time snapshot of all connected MCP servers and exposed capabilities.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct HostSnapshot {
    pub servers: Vec<McpServerSpec>,
    pub tools: Vec<McpToolSpec>,
    pub resources: Vec<McpResourceSpec>,
    pub prompts: Vec<McpPromptSpec>,
}

impl HostSnapshot {
    /// Count of servers currently eligible to accept tool invocations.
    #[must_use]
    pub fn callable_server_count(&self) -> usize {
        self.servers
            .iter()
            .filter(|s| s.health.accepts_calls())
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn builds_qualified_tool_and_counts_callable_servers() -> Result<()> {
        let tool = McpToolSpec::new(
            "github",
            "list_prs",
            "List open pull requests",
            json!({"type": "object"}),
            false,
        )?;
        assert_eq!(tool.qualified_name, "github::list_prs");

        let snap = HostSnapshot {
            servers: vec![
                McpServerSpec {
                    server_id: "github".to_owned(),
                    display_name: "GitHub".to_owned(),
                    transport: McpTransportKind::Stdio,
                    health: ServerHealth::Healthy,
                    protocol_version: "2025-03-26".to_owned(),
                    read_only: true,
                },
                McpServerSpec {
                    server_id: "bad".to_owned(),
                    display_name: "Quarantined".to_owned(),
                    transport: McpTransportKind::HttpSse,
                    health: ServerHealth::Quarantined,
                    protocol_version: "2025-03-26".to_owned(),
                    read_only: true,
                },
            ],
            tools: vec![tool],
            resources: Vec::new(),
            prompts: Vec::new(),
        };
        assert_eq!(snap.callable_server_count(), 1);
        Ok(())
    }
}
