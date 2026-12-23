//! Module `mcp_ecosystem::host::host_state`.
//!
//! Domain responsibility: runtime health map for registered MCP servers, active
//! tool counts, consecutive failure quarantine tracking, and host readiness phase.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::host::host_config::McpHostConfig;
use crate::host::host_types::ServerHealth;

/// Per-server runtime health and failure counters inside the MCP Host.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct McpServerRuntimeStatus {
    pub health: ServerHealth,
    pub tool_count: usize,
    pub consecutive_failures: u32,
    pub total_calls: u64,
}

/// Aggregate MCP Host state across all configured stdio and HTTP/SSE servers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HostState {
    pub servers: BTreeMap<String, McpServerRuntimeStatus>,
    pub quarantine_threshold: u32,
    pub in_flight_tool_calls: usize,
}

impl HostState {
    /// Initializes MCP Host runtime state validated against `config`.
    pub fn from_config(config: &McpHostConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            servers: BTreeMap::new(),
            quarantine_threshold: config.reconnect.consecutive_failures_to_quarantine.max(1),
            in_flight_tool_calls: 0,
        })
    }

    /// Registers or refreshes a server's discovered tool count and healthy status.
    pub fn mark_server_ready(&mut self, server_id: impl Into<String>, tool_count: usize) {
        let entry = self.servers.entry(server_id.into()).or_default();
        entry.health = ServerHealth::Healthy;
        entry.tool_count = tool_count;
        entry.consecutive_failures = 0;
    }

    /// Records a transport/tool failure and transitions server to degraded/quarantined.
    pub fn record_server_failure(&mut self, server_id: &str) -> ServerHealth {
        let entry = self.servers.entry(server_id.to_owned()).or_default();
        entry.consecutive_failures = entry.consecutive_failures.saturating_add(1);
        entry.health = if entry.consecutive_failures >= self.quarantine_threshold {
            ServerHealth::Quarantined
        } else {
            ServerHealth::Degraded
        };
        entry.health
    }

    /// Total tools currently advertised by healthy or degraded servers.
    #[must_use]
    pub fn total_available_tools(&self) -> usize {
        self.servers
            .values()
            .filter(|s| s.health != ServerHealth::Quarantined)
            .map(|s| s.tool_count)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quarantines_flapping_server_and_excludes_tools() {
        let mut cfg = McpHostConfig::default();
        cfg.reconnect.consecutive_failures_to_quarantine = 2;
        let mut st = HostState::from_config(&cfg).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            state.mark_server_ready("github", 14);
            assert_eq!(state.total_available_tools(), 14);
            assert_eq!(state.record_server_failure("github"), ServerHealth::Degraded);
            assert_eq!(state.record_server_failure("github"), ServerHealth::Quarantined);
            assert_eq!(state.total_available_tools(), 0);
        }
    }
}
