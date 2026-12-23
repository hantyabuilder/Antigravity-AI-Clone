//! Module `mcp_ecosystem::registry::registry_types`.
//!
//! Domain responsibility: qualified tool-name parsing/validation, server trust
//! tiers, tool-approval hints, and capability query filters for [`crate::registry`].

use serde::{Deserialize, Serialize};

use crate::error::{McpEcosystemError, Result};

/// Trust boundary assigned to a registered MCP server namespace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum McpTrustTier {
    /// Local first-party workspace tool shipped with the IDE.
    Builtin,
    /// User-configured local stdio server.
    #[default]
    LocalUserConfigured,
    /// Remote HTTPS/SSE third-party server requiring explicit confirmation on writes.
    RemoteVerified,
}

/// Risk annotation attached to an MCP tool for approval-gate UX.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ToolSideEffectClass {
    ReadOnly,
    #[default]
    MutatingLocal,
    ExternalNetworkWrite,
    Destructive,
}

/// Metadata descriptor associating an MCP namespace with trust and risk policies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisteredServerMeta {
    pub server_id: String,
    pub display_name: String,
    pub trust_tier: McpTrustTier,
    pub require_human_approval_for_writes: bool,
    pub enabled: bool,
}

/// Parsed `<server_id>::<tool_name>` qualified MCP tool reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QualifiedToolName<'a> {
    pub server_id: &'a str,
    pub tool_name: &'a str,
}

/// Splits a canonical `<server_id>::<tool_name>` identifier and validates both parts.
pub fn parse_qualified_tool_name(raw: &str) -> Result<QualifiedToolName<'_>> {
    let Some((server_id, tool_name)) = raw.split_once("::") else {
        return Err(McpEcosystemError::InvalidState(format!(
            "qualified MCP tool name '{raw}' missing '::' separator"
        )));
    };
    if server_id.trim().is_empty()
        || tool_name.trim().is_empty()
        || tool_name.contains("::")
        || server_id.chars().any(char::is_whitespace)
        || tool_name.chars().any(char::is_whitespace)
    {
        return Err(McpEcosystemError::InvalidState(format!(
            "malformed qualified MCP tool name '{raw}'"
        )));
    }
    Ok(QualifiedToolName {
        server_id,
        tool_name,
    })
}

/// Determines whether invoking a tool requires explicit human confirmation given trust + risk.
#[must_use]
pub const fn requires_approval_prompt(
    trust: McpTrustTier,
    side_effect: ToolSideEffectClass,
    server_requires_write_approval: bool,
) -> bool {
    match side_effect {
        ToolSideEffectClass::Destructive => true,
        ToolSideEffectClass::ReadOnly => false,
        ToolSideEffectClass::MutatingLocal | ToolSideEffectClass::ExternalNetworkWrite => {
            server_requires_write_approval || matches!(trust, McpTrustTier::RemoteVerified)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_qualified_tool_names_and_evaluates_approval_rules() -> Result<()> {
        let parsed = parse_qualified_tool_name("github::create_pull_request")?;
        assert_eq!(parsed.server_id, "github");
        assert_eq!(parsed.tool_name, "create_pull_request");
        assert!(parse_qualified_tool_name("missing_separator").is_err());

        assert!(!requires_approval_prompt(
            McpTrustTier::RemoteVerified,
            ToolSideEffectClass::ReadOnly,
            true
        ));
        assert!(requires_approval_prompt(
            McpTrustTier::LocalUserConfigured,
            ToolSideEffectClass::Destructive,
            false
        ));
        Ok(())
    }
}
