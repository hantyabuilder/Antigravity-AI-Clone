//! Module `mcp_ecosystem::registry::registry_config`.
//!
//! Domain responsibility: MCP tool-catalog capacity limits, server trust tier
//! defaults, schema collision policy, and approval prompt enforcement.

use serde::{Deserialize, Serialize};

use crate::error::{McpEcosystemError, Result};
use crate::registry::registry_types::McpTrustTier;

/// Governance settings controlling MCP server and capability registration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegistryConfig {
    pub max_registered_servers: usize,
    pub max_tools_per_server: usize,
    pub default_trust_tier: McpTrustTier,
    pub require_qualified_tool_names: bool,
    pub block_unapproved_remote_writes: bool,
}

impl Default for RegistryConfig {
    fn default() -> Self {
        Self {
            max_registered_servers: 32,
            max_tools_per_server: 128,
            default_trust_tier: McpTrustTier::LocalUserConfigured,
            require_qualified_tool_names: true,
            block_unapproved_remote_writes: true,
        }
    }
}

impl RegistryConfig {
    /// Validates non-zero server and per-server tool registration limits.
    pub fn validate(&self) -> Result<()> {
        if self.max_registered_servers == 0 || self.max_tools_per_server == 0 {
            return Err(McpEcosystemError::InvalidState(
                "MCP registry server and tool capacity bounds must be > 0".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_registry_capacity_limits() -> Result<()> {
        RegistryConfig::default().validate()?;
        let zero = RegistryConfig {
            max_tools_per_server: 0,
            ..RegistryConfig::default()
        };
        assert!(zero.validate().is_err());
        Ok(())
    }
}
