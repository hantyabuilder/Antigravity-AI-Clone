//! Module `mcp_ecosystem::http_sse::http_sse_types`.
//!
//! Domain responsibility: remote Streamable HTTP / SSE endpoint specifications,
//! session-ID header propagation, TLS/origin rules, and connection health state.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{McpEcosystemError, Result};

/// Connection status of a remote MCP Streamable HTTP / SSE endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum SseConnectionState {
    #[default]
    Disconnected,
    Connecting,
    Streaming,
    Reconnecting { attempt: u32 },
    FailedPermanent,
}

/// Endpoint descriptor for connecting to a remote MCP HTTP/SSE server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpSseEndpoint {
    pub server_id: String,
    pub endpoint_url: String,
    pub mcp_session_id: Option<String>,
    pub custom_headers: BTreeMap<String, String>,
    pub request_timeout_ms: u64,
    pub allow_insecure_localhost: bool,
}

impl HttpSseEndpoint {
    /// Validates HTTPS requirement (with optional localhost HTTP exception) and header safety.
    pub fn validate(&self) -> Result<()> {
        if self.server_id.trim().is_empty() {
            return Err(McpEcosystemError::InvalidState(
                "HTTP/SSE endpoint server_id cannot be empty".to_owned(),
            ));
        }
        let lower = self.endpoint_url.trim().to_ascii_lowercase();
        let is_https = lower.starts_with("https://");
        let is_localhost_http = self.allow_insecure_localhost
            && (lower.starts_with("http://localhost")
                || lower.starts_with("http://127.0.0.1")
                || lower.starts_with("http://[::1]"));
        if !is_https && !is_localhost_http {
            return Err(McpEcosystemError::Protocol(format!(
                "MCP HTTP/SSE endpoint '{}' must use HTTPS unless localhost testing is enabled",
                self.endpoint_url
            )));
        }
        if self.request_timeout_ms < 500 {
            return Err(McpEcosystemError::InvalidState(
                "HTTP/SSE request_timeout_ms must be >= 500ms".to_owned(),
            ));
        }
        for (k, v) in &self.custom_headers {
            if k.contains('\n') || k.contains('\r') || v.contains('\n') || v.contains('\r') {
                return Err(McpEcosystemError::Protocol(
                    "HTTP header contains illegal CR/LF injection character".to_owned(),
                ));
            }
        }
        Ok(())
    }
}

/// Statistics tracked over an active SSE event stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SseStreamStats {
    pub events_dispatched: u64,
    pub reconnect_count: u64,
    pub heartbeat_comments_seen: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_https_or_localhost_and_blocks_crlf_headers() -> Result<()> {
        let ok = HttpSseEndpoint {
            server_id: "linear-mcp".to_owned(),
            endpoint_url: "https://mcp.linear.app/sse".to_owned(),
            mcp_session_id: Some("sess-42".to_owned()),
            custom_headers: BTreeMap::new(),
            request_timeout_ms: 15_000,
            allow_insecure_localhost: true,
        };
        ok.validate()?;

        let bad = HttpSseEndpoint {
            endpoint_url: "http://remote.example.com/sse".to_owned(),
            ..ok
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
