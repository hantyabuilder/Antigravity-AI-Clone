//! LSP 3.17 `Content-Length` framed JSON-RPC 2.0 codec and incremental decoder.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{LspClientError, Result};

/// Safety ceiling preventing malformed `Content-Length` headers from exhausting memory.
pub const MAX_FRAME_BYTES: usize = 32 * 1024 * 1024;

/// Numeric or string identifier matching JSON-RPC 2.0 requests and responses.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RequestId {
    Number(i64),
    String(String),
}

/// Standard JSON-RPC 2.0 error object returned inside failed responses.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JsonRpcErrorObject {
    pub code: i64,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

/// Typed representation of every valid LSP JSON-RPC 2.0 frame.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum JsonRpcMessage {
    Response {
        jsonrpc: String,
        id: RequestId,
        #[serde(skip_serializing_if = "Option::is_none")]
        result: Option<Value>,
        #[serde(skip_serializing_if = "Option::is_none")]
        error: Option<JsonRpcErrorObject>,
    },
    Request {
        jsonrpc: String,
        id: RequestId,
        method: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        params: Option<Value>,
    },
    Notification {
        jsonrpc: String,
        method: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        params: Option<Value>,
    },
}

impl JsonRpcMessage {
    /// Constructs a JSON-RPC 2.0 request frame.
    #[must_use]
    pub fn request(id: i64, method: impl Into<String>, params: Option<Value>) -> Self {
        Self::Request {
            jsonrpc: "2.0".to_owned(),
            id: RequestId::Number(id),
            method: method.into(),
            params,
        }
    }

    /// Constructs a JSON-RPC 2.0 notification frame (no `id`).
    #[must_use]
    pub fn notification(method: impl Into<String>, params: Option<Value>) -> Self {
        Self::Notification {
            jsonrpc: "2.0".to_owned(),
            method: method.into(),
            params,
        }
    }

    /// Serializes this message into a `Content-Length` framed byte vector.
    pub fn encode_frame(&self) -> Result<Vec<u8>> {
        let body = serde_json::to_vec(self)?;
        if body.len() > MAX_FRAME_BYTES {
            return Err(LspClientError::Protocol(format!(
                "outgoing LSP frame ({} bytes) exceeds max limit",
                body.len()
            )));
        }
        let header = format!("Content-Length: {}\r\n\r\n", body.len());
        let mut frame = Vec::with_capacity(header.len() + body.len());
        frame.extend_from_slice(header.as_bytes());
        frame.extend_from_slice(&body);
        Ok(frame)
    }
}

/// Streaming decoder extracting framed JSON-RPC messages from arbitrary byte chunks.
#[derive(Debug, Default)]
pub struct JsonRpcDecoder {
    buffer: Vec<u8>,
}

impl JsonRpcDecoder {
    /// Creates an empty incremental decoder.
    #[must_use]
    pub fn new() -> Self {
        Self { buffer: Vec::new() }
    }

    /// Appends raw bytes read from a language server stdout pipe.
    pub fn push(&mut self, bytes: &[u8]) {
        self.buffer.extend_from_slice(bytes);
    }

    /// Attempts to decode the next complete framed message from buffered bytes.
    pub fn try_decode(&mut self) -> Result<Option<JsonRpcMessage>> {
        let Some(header_end) = find_header_terminator(&self.buffer) else {
            return Ok(None);
        };

        let header_bytes = &self.buffer[..header_end];
        let header_str = std::str::from_utf8(header_bytes).map_err(|err| {
            LspClientError::Protocol(format!("invalid UTF-8 in LSP frame header: {err}"))
        })?;
        let content_length = parse_content_length(header_str)?;
        if content_length > MAX_FRAME_BYTES {
            return Err(LspClientError::Protocol(format!(
                "incoming LSP frame ({content_length} bytes) exceeds max limit"
            )));
        }

        let body_start = header_end.saturating_add(4);
        let frame_end = body_start.saturating_add(content_length);
        if self.buffer.len() < frame_end {
            return Ok(None);
        }

        let msg: JsonRpcMessage = serde_json::from_slice(&self.buffer[body_start..frame_end])?;
        self.buffer.drain(..frame_end);
        Ok(Some(msg))
    }

    /// Number of unconsumed bytes remaining in the internal buffer.
    #[must_use]
    pub fn buffered_len(&self) -> usize {
        self.buffer.len()
    }
}

fn find_header_terminator(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|window| window == b"\r\n\r\n")
}

fn parse_content_length(header: &str) -> Result<usize> {
    for line in header.split("\r\n") {
        let Some((name, value)) = line.split_once(':') else {
            continue;
        };
        if name.trim().eq_ignore_ascii_case("content-length") {
            let parsed = value.trim().parse::<usize>().map_err(|err| {
                LspClientError::Protocol(format!("invalid Content-Length value: {err}"))
            })?;
            return Ok(parsed);
        }
    }
    Err(LspClientError::Protocol(
        "LSP frame header missing Content-Length".to_owned(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_fragmented_lsp_frames() -> Result<()> {
        let msg = JsonRpcMessage::request(
            7,
            "textDocument/didOpen",
            Some(serde_json::json!({ "uri": "file:///main.rs" })),
        );
        let frame = msg.encode_frame()?;
        let mid = frame.len() / 2;

        let mut decoder = JsonRpcDecoder::new();
        decoder.push(&frame[..mid]);
        assert!(decoder.try_decode()?.is_none());

        decoder.push(&frame[mid..]);
        let decoded = decoder.try_decode()?;
        assert_eq!(decoded, Some(msg));
        assert_eq!(decoder.buffered_len(), 0);
        Ok(())
    }

    #[test]
    fn rejects_header_without_content_length() {
        let mut decoder = JsonRpcDecoder::new();
        decoder.push(b"Content-Type: application/json\r\n\r\n{}");
        assert!(decoder.try_decode().is_err());
    }
}
