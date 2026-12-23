//! Module `lsp_client::jsonrpc::jsonrpc_config`.
//!
//! Domain responsibility: LSP `Content-Length` frame byte ceilings, pending
//! request timeouts, batching rules, and inbound read chunk sizing.

use serde::{Deserialize, Serialize};

use crate::error::{LspClientError, Result};
use crate::jsonrpc::jsonrpc_codec::MAX_FRAME_BYTES;

/// Transport configuration governing JSON-RPC 2.0 framing over stdio/sockets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonRpcConfig {
    pub max_frame_bytes: usize,
    pub max_pending_requests: usize,
    pub default_request_timeout_ms: u64,
    pub read_buffer_bytes: usize,
    pub allow_batch_envelopes: bool,
}

impl Default for JsonRpcConfig {
    fn default() -> Self {
        Self {
            max_frame_bytes: MAX_FRAME_BYTES,
            max_pending_requests: 512,
            default_request_timeout_ms: 10_000,
            read_buffer_bytes: 64 * 1024,
            allow_batch_envelopes: false,
        }
    }
}

impl JsonRpcConfig {
    /// Validates frame bounds, queue depth, and non-zero timeout durations.
    pub fn validate(&self) -> Result<()> {
        if self.max_frame_bytes == 0 || self.max_frame_bytes > MAX_FRAME_BYTES {
            return Err(LspClientError::InvalidState(format!(
                "jsonrpc max_frame_bytes must be within 1..={MAX_FRAME_BYTES}"
            )));
        }
        if self.max_pending_requests == 0
            || self.default_request_timeout_ms == 0
            || self.read_buffer_bytes == 0
        {
            return Err(LspClientError::InvalidState(
                "jsonrpc pending limit, timeout, and read buffer size must be > 0".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_jsonrpc_frame_and_timeout_bounds() -> Result<()> {
        JsonRpcConfig::default().validate()?;
        let oversize = JsonRpcConfig {
            max_frame_bytes: MAX_FRAME_BYTES + 1,
            ..JsonRpcConfig::default()
        };
        assert!(oversize.validate().is_err());
        Ok(())
    }
}
