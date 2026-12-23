//! Module `lsp_client::jsonrpc::jsonrpc_state`.
//!
//! Domain responsibility: JSON-RPC 2.0 session transport lifecycle, monotonic
//! request ID allocation, pending-request count tracking, and transport stats.

use serde::{Deserialize, Serialize};

use crate::error::{LspClientError, Result};
use crate::jsonrpc::jsonrpc_config::JsonRpcConfig;
use crate::jsonrpc::jsonrpc_types::JsonRpcTransportStats;

/// Connection phase of an LSP JSON-RPC stdio/socket stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JsonRpcTransportPhase {
    #[default]
    Disconnected,
    Connected,
    Draining,
    Closed,
}

/// Live transport bookkeeping state for an active JSON-RPC channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonRpcState {
    pub phase: JsonRpcTransportPhase,
    pub next_request_id: i64,
    pub in_flight_count: usize,
    pub max_in_flight: usize,
    pub stats: JsonRpcTransportStats,
}

impl JsonRpcState {
    /// Initializes disconnected transport state bounded by `config`.
    pub fn from_config(config: &JsonRpcConfig) -> Result<Self> {
        config.validate()?;
        Ok(Self {
            phase: JsonRpcTransportPhase::Disconnected,
            next_request_id: 1,
            in_flight_count: 0,
            max_in_flight: config.max_in_flight_requests,
            stats: JsonRpcTransportStats::default(),
        })
    }

    /// Allocates the next monotonic request ID and increments in-flight count.
    pub fn allocate_request_id(&mut self) -> Result<i64> {
        if self.phase != JsonRpcTransportPhase::Connected {
            return Err(LspClientError::InvalidState(
                "json-rpc transport is not connected".to_owned(),
            ));
        }
        if self.in_flight_count >= self.max_in_flight {
            return Err(LspClientError::InvalidState(
                "json-rpc max in-flight request limit reached".to_owned(),
            ));
        }
        let id = self.next_request_id;
        self.next_request_id = self.next_request_id.saturating_add(1);
        self.in_flight_count = self.in_flight_count.saturating_add(1);
        Ok(id)
    }

    /// Decrements in-flight counter when a response or timeout resolves a request.
    pub fn settle_request(&mut self) {
        self.in_flight_count = self.in_flight_count.saturating_sub(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocates_monotonic_ids_only_when_connected_and_within_cap() {
        let mut cfg = JsonRpcConfig::default();
        cfg.max_in_flight_requests = 2;
        let mut st = JsonRpcState::from_config(&cfg).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            assert!(state.allocate_request_id().is_err());
            state.phase = JsonRpcTransportPhase::Connected;
            assert_eq!(state.allocate_request_id().ok(), Some(1));
            assert_eq!(state.allocate_request_id().ok(), Some(2));
            assert!(state.allocate_request_id().is_err());
            state.settle_request();
            assert_eq!(state.allocate_request_id().ok(), Some(3));
        }
    }
}
