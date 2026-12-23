//! Module `lsp_client::transport::transport_engine`.
//!
//! Domain responsibility: bounded `Content-Length` framed JSON-RPC transport
//! buffer, outbound request correlation table with timeout sweeping, and
//! notification/response demultiplexing.

use crate::error::{LspClientError, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use tracing::debug;

/// Metadata stored for each in-flight JSON-RPC request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingRequest {
    pub id: u64,
    pub method: String,
    pub sent_at_ms: u64,
    pub timeout_ms: u64,
}

/// Decoded inbound message emitted by [`TransportEngine::drain_messages`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum InboundMessage {
    Response {
        id: u64,
        method: Option<String>,
        result: Option<Value>,
        error: Option<Value>,
    },
    Notification {
        method: String,
        params: Value,
    },
    ServerRequest {
        id: Value,
        method: String,
        params: Value,
    },
}

/// Limits controlling framing safety and in-flight correlation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransportConfig {
    pub max_body_bytes: usize,
    pub max_header_bytes: usize,
    pub default_timeout_ms: u64,
}

impl Default for TransportConfig {
    fn default() -> Self {
        Self {
            max_body_bytes: 16 * 1024 * 1024,
            max_header_bytes: 4 * 1024,
            default_timeout_ms: 15_000,
        }
    }
}

/// Stateful LSP byte-stream framer and request correlation tracker.
#[derive(Debug, Clone)]
pub struct TransportEngine {
    config: TransportConfig,
    recv_buf: Vec<u8>,
    pending: BTreeMap<u64, PendingRequest>,
    next_id: u64,
}

impl TransportEngine {
    /// Creates a new transport engine with validated safety limits.
    pub fn new(config: TransportConfig) -> Result<Self> {
        if config.max_body_bytes == 0 || config.max_header_bytes == 0 {
            return Err(LspClientError::InvalidState(
                "transport header and body limits must be greater than zero".to_owned(),
            ));
        }
        debug!(
            target: "lsp_client",
            max_body_bytes = config.max_body_bytes,
            "initialized TransportEngine"
        );
        Ok(Self {
            config,
            recv_buf: Vec::new(),
            pending: BTreeMap::new(),
            next_id: 1,
        })
    }

    /// Registers an outbound JSON-RPC request and returns `(id, framed_bytes)`.
    pub fn encode_request(
        &mut self,
        method: &str,
        params: Value,
        now_ms: u64,
        timeout_ms: Option<u64>,
    ) -> Result<(u64, Vec<u8>)> {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let payload = json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        });
        let body = serde_json::to_vec(&payload)?;
        if body.len() > self.config.max_body_bytes {
            return Err(LspClientError::Protocol(
                "outbound LSP payload exceeds max_body_bytes".to_owned(),
            ));
        }
        self.pending.insert(
            id,
            PendingRequest {
                id,
                method: method.to_owned(),
                sent_at_ms: now_ms,
                timeout_ms: timeout_ms.unwrap_or(self.config.default_timeout_ms),
            },
        );
        let header = format!("Content-Length: {}\r\n\r\n", body.len());
        let mut frame = Vec::with_capacity(header.len() + body.len());
        frame.extend_from_slice(header.as_bytes());
        frame.extend_from_slice(&body);
        Ok((id, frame))
    }

    /// Feeds raw bytes from stdout/socket and returns all completely framed messages.
    pub fn ingest_and_drain(&mut self, chunk: &[u8]) -> Result<Vec<InboundMessage>> {
        self.recv_buf.extend_from_slice(chunk);
        let mut messages = Vec::new();

        while let Some(header_end) = find_header_end(&self.recv_buf) {
            if header_end > self.config.max_header_bytes {
                self.recv_buf.clear();
                return Err(LspClientError::Protocol(
                    "LSP header exceeded max_header_bytes".to_owned(),
                ));
            }
            let header_bytes = &self.recv_buf[..header_end];
            let content_len = parse_content_length(header_bytes)?;
            if content_len > self.config.max_body_bytes {
                self.recv_buf.clear();
                return Err(LspClientError::Protocol(format!(
                    "LSP body length {content_len} exceeds max_body_bytes"
                )));
            }
            let body_start = header_end + 4;
            let frame_end = body_start.saturating_add(content_len);
            if self.recv_buf.len() < frame_end {
                break;
            }
            let body: Value = serde_json::from_slice(&self.recv_buf[body_start..frame_end])?;
            self.recv_buf.drain(0..frame_end);
            messages.push(self.classify_message(body)?);
        }

        if self.recv_buf.len() > self.config.max_header_bytes && find_header_end(&self.recv_buf).is_none() {
            self.recv_buf.clear();
            return Err(LspClientError::Protocol(
                "unterminated LSP header exceeded max_header_bytes".to_owned(),
            ));
        }

        Ok(messages)
    }

    /// Removes and returns all pending requests whose deadline has elapsed.
    pub fn sweep_timeouts(&mut self, now_ms: u64) -> Vec<PendingRequest> {
        let expired_ids: Vec<u64> = self
            .pending
            .iter()
            .filter(|(_, req)| now_ms.saturating_sub(req.sent_at_ms) >= req.timeout_ms)
            .map(|(id, _)| *id)
            .collect();
        let mut expired = Vec::with_capacity(expired_ids.len());
        for id in expired_ids {
            if let Some(req) = self.pending.remove(&id) {
                expired.push(req);
            }
        }
        expired
    }

    /// Number of currently pending outbound requests.
    #[must_use]
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    fn classify_message(&mut self, value: Value) -> Result<InboundMessage> {
        let method_opt = value.get("method").and_then(Value::as_str).map(str::to_owned);
        let id_opt = value.get("id").cloned();

        match (method_opt, id_opt) {
            (Some(method), Some(id)) => Ok(InboundMessage::ServerRequest {
                id,
                method,
                params: value.get("params").cloned().unwrap_or(Value::Null),
            }),
            (Some(method), None) => Ok(InboundMessage::Notification {
                method,
                params: value.get("params").cloned().unwrap_or(Value::Null),
            }),
            (None, Some(id_val)) => {
                let id = id_val
                    .as_u64()
                    .ok_or_else(|| LspClientError::Protocol("non-numeric response id".to_owned()))?;
                let matched_method = self.pending.remove(&id).map(|p| p.method);
                Ok(InboundMessage::Response {
                    id,
                    method: matched_method,
                    result: value.get("result").cloned(),
                    error: value.get("error").cloned(),
                })
            }
            (None, None) => Err(LspClientError::Protocol(
                "JSON-RPC message lacks both 'method' and 'id'".to_owned(),
            )),
        }
    }
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn parse_content_length(header: &[u8]) -> Result<usize> {
    let text = std::str::from_utf8(header)
        .map_err(|_| LspClientError::Protocol("LSP header is not valid UTF-8".to_owned()))?;
    for line in text.split("\r\n") {
        if let Some((name, val)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("Content-Length") {
                return val.trim().parse::<usize>().map_err(|_| {
                    LspClientError::Protocol(format!("invalid Content-Length value '{}'", val.trim()))
                });
            }
        }
    }
    Err(LspClientError::Protocol(
        "LSP frame missing Content-Length header".to_owned(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_partial_frames_and_correlates_response() -> Result<()> {
        let mut engine = TransportEngine::new(TransportConfig::default())?;
        let (req_id, _frame) = engine.encode_request("textDocument/hover", json!({}), 100, Some(500))?;
        assert_eq!(engine.pending_count(), 1);

        let body = format!(r#"{{"jsonrpc":"2.0","id":{req_id},"result":{{"contents":"ok"}}}}"#);
        let full = format!("Content-Length: {}\r\n\r\n{body}", body.len());
        let (first, second) = full.split_at(15);

        assert!(engine.ingest_and_drain(first.as_bytes())?.is_empty());
        let msgs = engine.ingest_and_drain(second.as_bytes())?;
        assert_eq!(msgs.len(), 1);
        assert!(matches!(
            &msgs[0],
            InboundMessage::Response { id, method: Some(m), .. } if *id == req_id && m == "textDocument/hover"
        ));
        assert_eq!(engine.pending_count(), 0);
        Ok(())
    }

    #[test]
    fn sweeps_expired_requests() -> Result<()> {
        let mut engine = TransportEngine::new(TransportConfig::default())?;
        engine.encode_request("a", json!(null), 100, Some(200))?;
        engine.encode_request("b", json!(null), 250, Some(500))?;
        let expired = engine.sweep_timeouts(350);
        assert_eq!(expired.len(), 1);
        assert_eq!(expired[0].method, "a");
        assert_eq!(engine.pending_count(), 1);
        Ok(())
    }
}
