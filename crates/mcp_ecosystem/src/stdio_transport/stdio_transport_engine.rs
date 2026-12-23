//! Newline-delimited JSON-RPC framing codec for MCP `stdio` subprocess transports.

use serde_json::Value;
use tracing::debug;

use crate::error::{McpEcosystemError, Result};

/// Safety limits guarding MCP stdio frame encoding and incremental decoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StdioTransportConfig {
    pub max_frame_bytes: usize,
}

impl Default for StdioTransportConfig {
    fn default() -> Self {
        Self {
            max_frame_bytes: 4 * 1024 * 1024,
        }
    }
}

/// Incremental NDJSON framer reading/writing single-line MCP JSON-RPC envelopes over stdio pipes.
#[derive(Debug, Clone)]
pub struct StdioTransportEngine {
    config: StdioTransportConfig,
    read_buffer: Vec<u8>,
}

impl StdioTransportEngine {
    /// Validates limits and constructs a fresh stdio framing codec.
    pub fn new(config: StdioTransportConfig) -> Result<Self> {
        if config.max_frame_bytes == 0 {
            return Err(McpEcosystemError::InvalidState(
                "stdio max_frame_bytes must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            config,
            read_buffer: Vec::new(),
        })
    }

    /// Serializes a JSON-RPC message into a compact single-line `\n`-terminated frame.
    pub fn encode_message(&self, message: &Value) -> Result<Vec<u8>> {
        let mut encoded = serde_json::to_vec(message)?;
        if encoded.contains(&b'\n') || encoded.contains(&b'\r') {
            return Err(McpEcosystemError::Protocol(
                "encoded MCP stdio frame contains raw newline byte".to_owned(),
            ));
        }
        if encoded.len() >= self.config.max_frame_bytes {
            return Err(McpEcosystemError::Protocol(format!(
                "encoded MCP frame ({} bytes) exceeds limit ({})",
                encoded.len(),
                self.config.max_frame_bytes
            )));
        }
        encoded.push(b'\n');
        Ok(encoded)
    }

    /// Appends raw bytes read from subprocess stdout and returns all complete JSON-RPC frames.
    pub fn push_bytes(&mut self, chunk: &[u8]) -> Result<Vec<Value>> {
        if self.read_buffer.len().saturating_add(chunk.len())
            > self.config.max_frame_bytes.saturating_mul(2)
        {
            self.read_buffer.clear();
            return Err(McpEcosystemError::Protocol(
                "MCP stdio buffer overflowed max frame allowance".to_owned(),
            ));
        }
        self.read_buffer.extend_from_slice(chunk);

        let mut messages = Vec::new();
        while let Some(newline_pos) = self.read_buffer.iter().position(|&b| b == b'\n') {
            let mut raw_line: Vec<u8> = self.read_buffer.drain(..=newline_pos).collect();
            raw_line.pop(); // drop trailing '\n'
            if raw_line.last() == Some(&b'\r') {
                raw_line.pop();
            }
            if raw_line.iter().all(|b| b.is_ascii_whitespace()) {
                continue;
            }
            if raw_line.len() > self.config.max_frame_bytes {
                return Err(McpEcosystemError::Protocol(format!(
                    "received MCP stdio frame ({} bytes) exceeds limit ({})",
                    raw_line.len(),
                    self.config.max_frame_bytes
                )));
            }
            let value: Value = serde_json::from_slice(&raw_line)?;
            messages.push(value);
        }

        if !messages.is_empty() {
            debug!(target: "mcp_ecosystem", frames = messages.len(), "decoded MCP stdio frames");
        }
        Ok(messages)
    }

    /// Bytes currently buffered waiting for a terminating newline.
    #[must_use]
    pub fn pending_bytes(&self) -> usize {
        self.read_buffer.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn encodes_and_incrementally_decodes_split_stdio_frames() -> Result<()> {
        let mut codec = StdioTransportEngine::new(StdioTransportConfig::default())?;
        let m1 = json!({"jsonrpc":"2.0","id":1,"method":"tools/list"});
        let m2 = json!({"jsonrpc":"2.0","id":2,"method":"resources/list"});
        let mut stream = codec.encode_message(&m1)?;
        stream.extend(codec.encode_message(&m2)?);

        let split = stream.len() / 2;
        let first = codec.push_bytes(&stream[..split])?;
        assert!(codec.pending_bytes() > 0 || !first.is_empty());
        let mut combined = first;
        combined.extend(codec.push_bytes(&stream[split..])?);
        assert_eq!(combined, vec![m1, m2]);
        assert_eq!(codec.pending_bytes(), 0);
        Ok(())
    }
}
