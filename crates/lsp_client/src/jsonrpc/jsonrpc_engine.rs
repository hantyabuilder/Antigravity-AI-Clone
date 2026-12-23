//! Module `lsp_client::jsonrpc::jsonrpc_engine`.
//!
//! Domain responsibility: stateful LSP 3.17 JSON-RPC request/response
//! correlation engine, cancellation framing (`$/cancelRequest`), incremental
//! `Content-Length` byte stream decoding, deadline expiration, and transport metrics.

use std::collections::HashMap;

use serde_json::{Value, json};
use tracing::debug;

use crate::error::{LspClientError, Result};

use super::jsonrpc_codec::{
    JsonRpcErrorObject, JsonRpcMessage, MAX_FRAME_BYTES, RequestId,
};
use super::jsonrpc_types::{
    JsonRpcErrorCode, JsonRpcTransportStats, PendingRequestMeta,
};

/// Result returned when resolving an inbound JSON-RPC response frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedResponse {
    pub request: PendingRequestMeta,
    pub result: Option<Value>,
    pub error: Option<JsonRpcErrorObject>,
}

/// Stateful JSON-RPC 2.0 session router managing request IDs, framing, and timeouts.
#[derive(Debug, Default)]
pub struct JsonRpcEngine {
    next_id: i64,
    pending: HashMap<RequestId, PendingRequestMeta>,
    rx_buffer: Vec<u8>,
    stats: JsonRpcTransportStats,
}

impl JsonRpcEngine {
    /// Initializes a new JSON-RPC transport correlation engine starting at request ID `1`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            next_id: 1,
            pending: HashMap::new(),
            rx_buffer: Vec::new(),
            stats: JsonRpcTransportStats::default(),
        }
    }

    /// Returns cumulative transport framing counters.
    #[must_use]
    pub const fn stats(&self) -> JsonRpcTransportStats {
        self.stats
    }

    /// Returns number of currently in-flight unacknowledged requests.
    #[must_use]
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    /// Allocates a sequential request ID, registers deadline tracking, and encodes a framed payload.
    pub fn begin_request(
        &mut self,
        method: impl Into<String>,
        params: Option<Value>,
        now_ms: u64,
        timeout_ms: u64,
    ) -> Result<(RequestId, Vec<u8>)> {
        let id_num = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let req_id = RequestId::Number(id_num);
        let method_name = method.into();

        let msg = JsonRpcMessage::request(id_num, method_name.clone(), params);
        let frame = msg.encode_frame()?;

        self.pending.insert(
            req_id.clone(),
            PendingRequestMeta::new(req_id.clone(), method_name, now_ms, timeout_ms),
        );
        self.stats.frames_sent = self.stats.frames_sent.saturating_add(1);
        self.stats.bytes_sent = self.stats.bytes_sent.saturating_add(frame.len() as u64);
        Ok((req_id, frame))
    }

    /// Marks an in-flight request cancelled and encodes an LSP `$/cancelRequest` notification frame.
    pub fn cancel_request(&mut self, id: &RequestId) -> Result<Vec<u8>> {
        let meta = self.pending.get_mut(id).ok_or_else(|| {
            LspClientError::NotFound(format!("cannot cancel unknown request {id:?}"))
        })?;
        meta.cancelled = true;
        self.stats.cancelled_requests = self.stats.cancelled_requests.saturating_add(1);

        let id_val = match id {
            RequestId::Number(n) => json!(n),
            RequestId::String(s) => json!(s),
        };
        let notif = JsonRpcMessage::notification("$/cancelRequest", Some(json!({ "id": id_val })));
        let frame = notif.encode_frame()?;
        self.stats.frames_sent = self.stats.frames_sent.saturating_add(1);
        self.stats.bytes_sent = self.stats.bytes_sent.saturating_add(frame.len() as u64);
        Ok(frame)
    }

    /// Feeds raw stdout bytes from an LSP server and extracts complete [`JsonRpcMessage`] frames.
    pub fn feed_bytes(&mut self, chunk: &[u8]) -> Result<Vec<JsonRpcMessage>> {
        self.rx_buffer.extend_from_slice(chunk);
        self.stats.bytes_received = self.stats.bytes_received.saturating_add(chunk.len() as u64);

        let mut messages = Vec::new();
        loop {
            let Some(header_end) = find_header_delimiter(&self.rx_buffer) else {
                break;
            };
            let header_str = std::str::from_utf8(&self.rx_buffer[..header_end]).map_err(|_| {
                self.stats.malformed_frames = self.stats.malformed_frames.saturating_add(1);
                LspClientError::Protocol("LSP frame header contains invalid UTF-8".to_owned())
            })?;
            let content_len = parse_content_length(header_str).inspect_err(|_| {
                self.stats.malformed_frames = self.stats.malformed_frames.saturating_add(1);
            })?;
            let body_start = header_end + 4;
            let frame_end = body_start.checked_add(content_len).ok_or_else(|| {
                LspClientError::Protocol("LSP Content-Length overflow".to_owned())
            })?;
            if self.rx_buffer.len() < frame_end {
                break;
            }
            let body = &self.rx_buffer[body_start..frame_end];
            let msg: JsonRpcMessage = serde_json::from_slice(body).map_err(|err| {
                self.stats.malformed_frames = self.stats.malformed_frames.saturating_add(1);
                LspClientError::Serialization(err)
            })?;
            self.rx_buffer.drain(..frame_end);
            self.stats.frames_received = self.stats.frames_received.saturating_add(1);
            messages.push(msg);
        }

        Ok(messages)
    }

    /// Correlates a server response frame against its pending outgoing request metadata.
    pub fn resolve_response(
        &mut self,
        id: &RequestId,
        result: Option<Value>,
        error: Option<JsonRpcErrorObject>,
    ) -> Result<ResolvedResponse> {
        let meta = self.pending.remove(id).ok_or_else(|| {
            LspClientError::NotFound(format!("response received for untracked request {id:?}"))
        })?;
        if let Some(err) = &error {
            let typed = JsonRpcErrorCode::from_code(err.code);
            debug!(
                target: "lsp_client",
                method = %meta.method,
                code = err.code,
                retryable = typed.is_retryable(),
                "LSP request returned error"
            );
        }
        Ok(ResolvedResponse {
            request: meta,
            result,
            error,
        })
    }

    /// Evicts and returns all pending requests whose deadline elapsed as of `now_ms`.
    pub fn expire_timeouts(&mut self, now_ms: u64) -> Vec<PendingRequestMeta> {
        let expired_ids: Vec<RequestId> = self
            .pending
            .iter()
            .filter_map(|(id, meta)| {
                if meta.is_timed_out(now_ms) {
                    Some(id.clone())
                } else {
                    None
                }
            })
            .collect();

        let mut expired = Vec::with_capacity(expired_ids.len());
        for id in expired_ids {
            if let Some(meta) = self.pending.remove(&id) {
                expired.push(meta);
            }
        }
        expired
    }
}

fn find_header_delimiter(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn parse_content_length(header: &str) -> Result<usize> {
    for line in header.split("\r\n") {
        if let Some((name, val)) = line.split_once(':') {
            if name.trim().eq_ignore_ascii_case("Content-Length") {
                let len = val.trim().parse::<usize>().map_err(|_| {
                    LspClientError::Protocol(format!("invalid Content-Length '{val}'"))
                })?;
                if len > MAX_FRAME_BYTES {
                    return Err(LspClientError::Protocol(format!(
                        "Content-Length {len} exceeds {MAX_FRAME_BYTES} byte cap"
                    )));
                }
                return Ok(len);
            }
        }
    }
    Err(LspClientError::Protocol(
        "missing Content-Length header in LSP frame".to_owned(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_decodes_and_correlates_split_lsp_frames() -> Result<()> {
        let mut engine = JsonRpcEngine::new();
        let (req_id, frame) = engine.begin_request(
            "textDocument/hover",
            Some(json!({ "line": 4 })),
            1_000,
            5_000,
        )?;
        assert_eq!(engine.pending_count(), 1);
        assert!(String::from_utf8_lossy(&frame).starts_with("Content-Length: "));

        let response_frame = JsonRpcMessage::Response {
            jsonrpc: "2.0".to_owned(),
            id: req_id.clone(),
            result: Some(json!({ "contents": "fn new()" })),
            error: None,
        }
        .encode_frame()?;

        let split = response_frame.len() / 2;
        assert!(engine.feed_bytes(&response_frame[..split])?.is_empty());
        let msgs = engine.feed_bytes(&response_frame[split..])?;
        assert_eq!(msgs.len(), 1);

        if let JsonRpcMessage::Response { id, result, error, .. } = &msgs[0] {
            let resolved = engine.resolve_response(id, result.clone(), error.clone())?;
            assert_eq!(resolved.request.method, "textDocument/hover");
            assert!(resolved.error.is_none());
        } else {
            return Err(LspClientError::Protocol("expected response frame".to_owned()));
        }

        assert_eq!(engine.pending_count(), 0);
        assert_eq!(engine.stats().frames_received, 1);
        Ok(())
    }

    #[test]
    fn cancels_and_expires_timed_out_requests() -> Result<()> {
        let mut engine = JsonRpcEngine::new();
        let (id_a, _) = engine.begin_request("initialize", None, 100, 500)?;
        let cancel_frame = engine.cancel_request(&id_a)?;
        assert!(String::from_utf8_lossy(&cancel_frame).contains("$/cancelRequest"));

        let timed_out = engine.expire_timeouts(600);
        assert_eq!(timed_out.len(), 1);
        assert!(timed_out[0].cancelled);
        assert_eq!(engine.pending_count(), 0);
        Ok(())
    }
}
