//! Module `mcp_ecosystem::http_sse::http_sse_config`.
//!
//! Domain responsibility: Streamable HTTP / SSE reconnect backoff caps, keepalive
//! heartbeat intervals, TLS enforcement, and event-size bounds for remote MCPs.

use serde::{Deserialize, Serialize};

use crate::error::{McpEcosystemError, Result};

/// Network transport policy governing remote MCP HTTP/SSE connections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpSseConfig {
    pub connect_timeout_ms: u64,
    pub stream_idle_timeout_ms: u64,
    pub max_event_bytes: usize,
    pub max_reconnect_attempts: u32,
    pub require_https_for_non_local: bool,
}

impl Default for HttpSseConfig {
    fn default() -> Self {
        Self {
            connect_timeout_ms: 5_000,
            stream_idle_timeout_ms: 60_000,
            max_event_bytes: 8 * 1024 * 1024,
            max_reconnect_attempts: 5,
            require_https_for_non_local: true,
        }
    }
}

impl HttpSseConfig {
    /// Validates positive network timeouts and minimum event framing budgets.
    pub fn validate(&self) -> Result<()> {
        if self.connect_timeout_ms == 0 || self.stream_idle_timeout_ms < self.connect_timeout_ms {
            return Err(McpEcosystemError::InvalidState(
                "HTTP/SSE stream_idle_timeout_ms must be >= connect_timeout_ms > 0".to_owned(),
            ));
        }
        if self.max_event_bytes < 4_096 {
            return Err(McpEcosystemError::InvalidState(
                "HTTP/SSE max_event_bytes must be >= 4096".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_http_sse_timeouts_and_frame_limits() -> Result<()> {
        HttpSseConfig::default().validate()?;
        let bad = HttpSseConfig {
            max_event_bytes: 512,
            ..HttpSseConfig::default()
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
