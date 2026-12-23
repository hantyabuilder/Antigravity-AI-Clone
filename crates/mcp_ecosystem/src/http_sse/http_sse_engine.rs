//! Streamable HTTP/SSE event parser and reconnect backoff controller for MCP remote transports.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{McpEcosystemError, Result};

/// Reconnect policy bounding retry storms against unstable remote MCP servers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpSseConfig {
    pub base_backoff_ms: u64,
    pub max_backoff_ms: u64,
    pub max_reconnect_attempts: u32,
}

impl Default for HttpSseConfig {
    fn default() -> Self {
        Self {
            base_backoff_ms: 500,
            max_backoff_ms: 15_000,
            max_reconnect_attempts: 6,
        }
    }
}

/// Complete Server-Sent Event frame emitted per the W3C EventSource specification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SseEvent {
    pub id: Option<String>,
    pub event: String,
    pub data: String,
    pub retry_ms: Option<u64>,
}

/// Reconnect decision emitted after an SSE stream disconnects unexpectedly.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReconnectDecision {
    RetryAfter { attempt: u32, delay_ms: u64 },
    GiveUp { attempts: u32 },
}

/// Incremental SSE parser tracking `Last-Event-ID`, server-requested `retry:`, and backoff state.
#[derive(Debug, Clone)]
pub struct HttpSseEngine {
    config: HttpSseConfig,
    line_buffer: String,
    current_id: Option<String>,
    current_event: Option<String>,
    current_data: Vec<String>,
    current_retry_ms: Option<u64>,
    last_event_id: Option<String>,
    reconnect_attempts: u32,
}

impl HttpSseEngine {
    /// Validates retry bounds and creates a fresh SSE transport state machine.
    pub fn new(config: HttpSseConfig) -> Result<Self> {
        if config.base_backoff_ms == 0 || config.max_backoff_ms < config.base_backoff_ms {
            return Err(McpEcosystemError::InvalidState(
                "invalid SSE reconnect backoff bounds".to_owned(),
            ));
        }
        Ok(Self {
            config,
            line_buffer: String::new(),
            current_id: None,
            current_event: None,
            current_data: Vec::new(),
            current_retry_ms: None,
            last_event_id: None,
            reconnect_attempts: 0,
        })
    }

    /// Feeds a decoded UTF-8 SSE chunk and returns every completed [`SseEvent`].
    pub fn push_chunk(&mut self, chunk: &str) -> Vec<SseEvent> {
        self.line_buffer.push_str(chunk);
        let mut emitted = Vec::new();

        while let Some(nl_pos) = self.line_buffer.find('\n') {
            let mut line: String = self.line_buffer.drain(..=nl_pos).collect();
            line.pop(); // remove '\n'
            if line.ends_with('\r') {
                line.pop();
            }
            if let Some(ev) = self.process_line(&line) {
                emitted.push(ev);
            }
        }

        if !emitted.is_empty() {
            debug!(target: "mcp_ecosystem", count = emitted.len(), "parsed MCP SSE events");
        }
        emitted
    }

    /// Returns the latest `Last-Event-ID` header value for stream resumption.
    #[must_use]
    pub fn last_event_id(&self) -> Option<&str> {
        self.last_event_id.as_deref()
    }

    /// Resets reconnect counters after a successful stream handshake.
    pub fn mark_connected(&mut self) {
        self.reconnect_attempts = 0;
    }

    /// Computes the next reconnect delay honoring server-supplied `retry:` hints.
    pub fn next_reconnect(&mut self) -> ReconnectDecision {
        self.reconnect_attempts = self.reconnect_attempts.saturating_add(1);
        if self.reconnect_attempts > self.config.max_reconnect_attempts {
            return ReconnectDecision::GiveUp {
                attempts: self.reconnect_attempts,
            };
        }
        let shift = self.reconnect_attempts.saturating_sub(1).min(20);
        let base = self.current_retry_ms.unwrap_or(self.config.base_backoff_ms);
        let delay_ms = base
            .saturating_mul(1u64 << shift)
            .min(self.config.max_backoff_ms);
        ReconnectDecision::RetryAfter {
            attempt: self.reconnect_attempts,
            delay_ms,
        }
    }

    fn process_line(&mut self, line: &str) -> Option<SseEvent> {
        if line.is_empty() {
            return self.flush_event();
        }
        if line.starts_with(':') {
            return None; // heartbeat comment
        }
        let (field, raw_val) = match line.split_once(':') {
            Some((f, v)) => (f, v.strip_prefix(' ').unwrap_or(v)),
            None => (line, ""),
        };
        match field {
            "id" => {
                if !raw_val.contains('\0') {
                    self.current_id = Some(raw_val.to_owned());
                }
            }
            "event" => {
                self.current_event = Some(raw_val.to_owned());
            }
            "data" => {
                self.current_data.push(raw_val.to_owned());
            }
            "retry" => {
                if let Ok(ms) = raw_val.parse::<u64>() {
                    self.current_retry_ms = Some(ms.max(1));
                }
            }
            _ => {}
        }
        None
    }

    fn flush_event(&mut self) -> Option<SseEvent> {
        let id = self.current_id.take();
        let event = self.current_event.take().unwrap_or_else(|| "message".to_owned());
        let retry_ms = self.current_retry_ms;
        if let Some(ref val) = id {
            self.last_event_id = Some(val.clone());
        }
        if self.current_data.is_empty() {
            return None;
        }
        let data = self.current_data.join("\n");
        self.current_data.clear();
        Some(SseEvent {
            id,
            event,
            data,
            retry_ms,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multiline_sse_and_tracks_last_event_id_and_backoff() -> Result<()> {
        let mut engine = HttpSseEngine::new(HttpSseConfig {
            base_backoff_ms: 200,
            max_backoff_ms: 1_000,
            max_reconnect_attempts: 2,
        })?;
        let chunk = ": ping\nid: 42\nevent: endpoint\nretry: 300\ndata: line1\ndata: line2\n\n";
        let events = engine.push_chunk(chunk);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].event, "endpoint");
        assert_eq!(events[0].data, "line1\nline2");
        assert_eq!(engine.last_event_id(), Some("42"));

        assert_eq!(
            engine.next_reconnect(),
            ReconnectDecision::RetryAfter {
                attempt: 1,
                delay_ms: 300
            }
        );
        assert_eq!(
            engine.next_reconnect(),
            ReconnectDecision::RetryAfter {
                attempt: 2,
                delay_ms: 600
            }
        );
        assert_eq!(
            engine.next_reconnect(),
            ReconnectDecision::GiveUp { attempts: 3 }
        );
        Ok(())
    }
}
