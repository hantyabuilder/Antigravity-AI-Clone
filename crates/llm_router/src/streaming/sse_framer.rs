//! Module `llm_router::streaming::sse_framer`.
//!
//! Domain responsibility: bounded, CRLF/LF/CR-tolerant Server-Sent Events
//! (SSE) incremental frame parser for local `llama.cpp` and cloud LLM streams.

use crate::error::{LlmRouterError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Default maximum buffered bytes for a single incomplete SSE event (4 MiB).
pub const DEFAULT_MAX_SSE_EVENT_BYTES: usize = 4 * 1024 * 1024;

/// A single decoded Server-Sent Event frame.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct SseFrame {
    pub event: Option<String>,
    pub id: Option<String>,
    pub retry_ms: Option<u64>,
    pub data: String,
}

impl SseFrame {
    /// Returns `true` when the payload carries the `[DONE]` stream sentinel.
    #[must_use]
    pub fn is_done(&self) -> bool {
        self.data.trim() == "[DONE]"
    }

    /// Parses the frame's `data` field as JSON when non-empty.
    pub fn parse_data_json<T: serde::de::DeserializeOwned>(&self) -> Result<T> {
        Ok(serde_json::from_str(self.data.trim())?)
    }
}

/// Incremental line-and-event SSE framer handling arbitrary chunk splits.
#[derive(Debug, Clone)]
pub struct SseFramer {
    max_event_bytes: usize,
    line_buf: Vec<u8>,
    last_was_cr: bool,
    current_event: Option<String>,
    current_id: Option<String>,
    current_retry: Option<u64>,
    data_lines: Vec<String>,
    pending_bytes: usize,
}

impl Default for SseFramer {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_SSE_EVENT_BYTES)
    }
}

impl SseFramer {
    /// Creates an SSE framer enforcing an explicit `max_event_bytes` cap.
    #[must_use]
    pub fn new(max_event_bytes: usize) -> Self {
        Self {
            max_event_bytes: max_event_bytes.max(1024),
            line_buf: Vec::with_capacity(512),
            last_was_cr: false,
            current_event: None,
            current_id: None,
            current_retry: None,
            data_lines: Vec::new(),
            pending_bytes: 0,
        }
    }

    /// Feeds an arbitrary chunk of bytes and returns all completed [`SseFrame`]s.
    pub fn push_bytes(&mut self, chunk: &[u8]) -> Result<Vec<SseFrame>> {
        let mut frames = Vec::new();
        for &byte in chunk {
            if self.last_was_cr {
                self.last_was_cr = false;
                if byte == b'\n' {
                    continue;
                }
            }

            if byte == b'\r' {
                self.last_was_cr = true;
                self.process_line_buf(&mut frames)?;
            } else if byte == b'\n' {
                self.process_line_buf(&mut frames)?;
            } else {
                self.pending_bytes = self.pending_bytes.saturating_add(1);
                if self.pending_bytes > self.max_event_bytes {
                    return Err(LlmRouterError::Protocol(format!(
                        "SSE event exceeded max_event_bytes ({})",
                        self.max_event_bytes
                    )));
                }
                self.line_buf.push(byte);
            }
        }
        Ok(frames)
    }

    /// Flushes any trailing buffered line or pending frame when EOF is reached.
    pub fn finish(&mut self) -> Result<Option<SseFrame>> {
        let mut frames = Vec::new();
        if !self.line_buf.is_empty() {
            self.process_line_buf(&mut frames)?;
        }
        if let Some(frame) = self.flush_frame() {
            frames.push(frame);
        }
        Ok(frames.into_iter().next())
    }

    fn process_line_buf(&mut self, out: &mut Vec<SseFrame>) -> Result<()> {
        let raw = std::mem::take(&mut self.line_buf);
        let line = String::from_utf8(raw).map_err(|err| {
            LlmRouterError::Protocol(format!("SSE stream contains invalid UTF-8: {err}"))
        })?;

        if line.is_empty() {
            if let Some(frame) = self.flush_frame() {
                debug!(
                    target: "llm_router",
                    event = ?frame.event,
                    bytes = frame.data.len(),
                    "decoded SSE frame"
                );
                out.push(frame);
            }
            return Ok(());
        }

        // Ignore SSE comment / heartbeat lines starting with ':'.
        if line.starts_with(':') {
            return Ok(());
        }

        let (field, value) = match line.split_once(':') {
            Some((k, v)) => (k, v.strip_prefix(' ').unwrap_or(v)),
            None => (line.as_str(), ""),
        };

        match field {
            "event" => self.current_event = Some(value.to_owned()),
            "id" => {
                if !value.contains('\0') {
                    self.current_id = Some(value.to_owned());
                }
            }
            "retry" => {
                if let Ok(ms) = value.parse::<u64>() {
                    self.current_retry = Some(ms);
                }
            }
            "data" => self.data_lines.push(value.to_owned()),
            _ => {}
        }
        Ok(())
    }

    fn flush_frame(&mut self) -> Option<SseFrame> {
        let has_payload = !self.data_lines.is_empty()
            || self.current_event.is_some()
            || self.current_id.is_some()
            || self.current_retry.is_some();

        if !has_payload {
            self.pending_bytes = 0;
            return None;
        }

        let data = self.data_lines.join("\n");
        self.data_lines.clear();
        self.pending_bytes = 0;

        Some(SseFrame {
            event: self.current_event.take(),
            id: self.current_id.take(),
            retry_ms: self.current_retry.take(),
            data,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reassembles_chunked_multiline_and_crlf_sse_frames() -> Result<()> {
        let mut framer = SseFramer::default();
        let part1 = b": heartbeat\r\nevent: content_block_delta\r\ndata: {\"a\":";
        let part2 = b"1}\r\ndata: second_line\n\ndata: [DONE]\n\n";

        let f1 = framer.push_bytes(part1)?;
        assert!(f1.is_empty());

        let f2 = framer.push_bytes(part2)?;
        assert_eq!(f2.len(), 2);
        assert_eq!(f2[0].event.as_deref(), Some("content_block_delta"));
        assert_eq!(f2[0].data, "{\"a\":1}\nsecond_line");
        assert!(f2[1].is_done());
        Ok(())
    }

    #[test]
    fn enforces_max_event_bytes_limit() {
        let mut framer = SseFramer::new(1024);
        let huge = vec![b'x'; 2048];
        assert!(framer.push_bytes(&huge).is_err());
    }
}
