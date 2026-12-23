//! Module `mcp_ecosystem::host::host_config`.
//!
//! Domain responsibility: host-wide server registration caps, tool call concurrency
//! and timeout settings, quarantine thresholds, and capability namespace validation.

use serde::{Deserialize, Serialize};

use crate::error::{McpEcosystemError, Result};

use super::host_types::McpTransportKind;

/// Circuit-breaker and reconnect rules protecting the MCP host from flapping servers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostReconnectPolicy {
    pub consecutive_failures_to_quarantine: u32,
    pub initial_backoff_ms: u64,
    pub max_backoff_ms: u64,
    pub reset_after_healthy_ms: u64,
}

impl Default for HostReconnectPolicy {
    fn default() -> Self {
        Self {
            consecutive_failures_to_quarantine: 5,
            initial_backoff_ms: 500,
            max_backoff_ms: 30_000,
            reset_after_healthy_ms: 60_000,
        }
    }
}

impl HostReconnectPolicy {
    /// Computes exponential reconnect backoff delay capped at `max_backoff_ms`.
    #[must_use]
    pub fn backoff_ms_for_failure(self, failure_count: u32) -> u64 {
        let shift = failure_count.saturating_sub(1).min(16);
        let scaled = self.initial_backoff_ms.saturating_mul(1_u64 << shift);
        scaled.min(self.max_backoff_ms)
    }
}

/// Global supervisor settings for [`super::host_engine::HostEngine`] (or host runtime).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpHostConfig {
    pub max_servers: usize,
    pub max_concurrent_tool_calls: usize,
    pub default_tool_timeout_ms: u64,
    pub allowed_transports: Vec<McpTransportKind>,
    pub require_approval_for_writes: bool,
    pub reconnect: HostReconnectPolicy,
}

impl Default for McpHostConfig {
    fn default() -> Self {
        Self {
            max_servers: 32,
            max_concurrent_tool_calls: 16,
            default_tool_timeout_ms: 30_000,
            allowed_transports: vec![McpTransportKind::Stdio, McpTransportKind::HttpSse],
            require_approval_for_writes: true,
            reconnect: HostReconnectPolicy::default(),
        }
    }
}

impl McpHostConfig {
    /// Validates capacity bounds, timeouts, and permitted transports.
    pub fn validate(&self) -> Result<()> {
        if self.max_servers == 0 || self.max_concurrent_tool_calls == 0 {
            return Err(McpEcosystemError::InvalidState(
                "MCP host max_servers and max_concurrent_tool_calls must be > 0".to_owned(),
            ));
        }
        if self.default_tool_timeout_ms == 0 {
            return Err(McpEcosystemError::InvalidState(
                "MCP host default_tool_timeout_ms must be > 0".to_owned(),
            ));
        }
        if self.allowed_transports.is_empty() {
            return Err(McpEcosystemError::InvalidState(
                "MCP host must permit at least one transport kind".to_owned(),
            ));
        }
        if self.reconnect.max_backoff_ms < self.reconnect.initial_backoff_ms {
            return Err(McpEcosystemError::InvalidState(
                "MCP host max_backoff_ms must be >= initial_backoff_ms".to_owned(),
            ));
        }
        Ok(())
    }

    /// Returns `true` if `transport` is enabled by the host configuration.
    #[must_use]
    pub fn permits_transport(&self, transport: McpTransportKind) -> bool {
        self.allowed_transports.contains(&transport)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_host_config_and_exponential_backoff() -> Result<()> {
        let cfg = McpHostConfig::default();
        cfg.validate()?;
        assert!(cfg.permits_transport(McpTransportKind::Stdio));
        assert_eq!(cfg.reconnect.backoff_ms_for_failure(1), 500);
        assert_eq!(cfg.reconnect.backoff_ms_for_failure(3), 2_000);
        assert_eq!(cfg.reconnect.backoff_ms_for_failure(20), 30_000);

        let bad = McpHostConfig {
            allowed_transports: Vec::new(),
            ..cfg
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
