//! Typed Chrome DevTools Protocol (CDP) command builder and message codec.

use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{BrowserSubagentError, Result};

/// Outgoing CDP command frame transmitted over the browser WebSocket target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CdpCommand {
    pub id: u64,
    pub method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "sessionId")]
    pub session_id: Option<String>,
}

/// CDP protocol error payload returned when a domain command fails.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CdpErrorPayload {
    pub code: i64,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

/// Incoming CDP frame decoded from a WebSocket text message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum CdpIncoming {
    Response {
        id: u64,
        #[serde(default)]
        result: Option<Value>,
        #[serde(default)]
        error: Option<CdpErrorPayload>,
        #[serde(default, rename = "sessionId")]
        session_id: Option<String>,
    },
    Event {
        method: String,
        #[serde(default)]
        params: Value,
        #[serde(default, rename = "sessionId")]
        session_id: Option<String>,
    },
}

/// Monotonic command factory producing strongly-structured CDP domain messages.
#[derive(Debug)]
pub struct CdpProtocol {
    next_id: AtomicU64,
}

impl Default for CdpProtocol {
    fn default() -> Self {
        Self::new()
    }
}

impl CdpProtocol {
    /// Creates a new protocol sequencer starting at command ID `1`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            next_id: AtomicU64::new(1),
        }
    }

    /// Allocates the next unique CDP command identifier.
    #[must_use]
    pub fn allocate_id(&self) -> u64 {
        self.next_id.fetch_add(1, Ordering::Relaxed)
    }

    /// Builds a `Page.navigate` command for the given target URL.
    #[must_use]
    pub fn page_navigate(&self, url: &str, session_id: Option<String>) -> CdpCommand {
        CdpCommand {
            id: self.allocate_id(),
            method: "Page.navigate".to_owned(),
            params: Some(serde_json::json!({ "url": url })),
            session_id,
        }
    }

    /// Builds an `Accessibility.getFullAXTree` snapshot command.
    #[must_use]
    pub fn get_full_ax_tree(&self, session_id: Option<String>) -> CdpCommand {
        CdpCommand {
            id: self.allocate_id(),
            method: "Accessibility.getFullAXTree".to_owned(),
            params: None,
            session_id,
        }
    }

    /// Builds a `Page.captureScreenshot` command encoding PNG or WebP output.
    #[must_use]
    pub fn capture_screenshot(&self, format: &str, quality: Option<u8>, session_id: Option<String>) -> CdpCommand {
        let mut params = serde_json::json!({ "format": format });
        if let Some(q) = quality {
            params["quality"] = serde_json::json!(q.min(100));
        }
        CdpCommand {
            id: self.allocate_id(),
            method: "Page.captureScreenshot".to_owned(),
            params: Some(params),
            session_id,
        }
    }

    /// Builds a `Page.startScreencast` command for WebP QA recording.
    #[must_use]
    pub fn start_screencast(
        &self,
        quality: u8,
        max_width: u32,
        max_height: u32,
        session_id: Option<String>,
    ) -> CdpCommand {
        CdpCommand {
            id: self.allocate_id(),
            method: "Page.startScreencast".to_owned(),
            params: Some(serde_json::json!({
                "format": "webp",
                "quality": quality.min(100),
                "maxWidth": max_width,
                "maxHeight": max_height,
                "everyNthFrame": 1
            })),
            session_id,
        }
    }

    /// Builds an `Input.dispatchMouseEvent` click sequence command.
    #[must_use]
    pub fn mouse_event(
        &self,
        event_type: &str,
        x: f64,
        y: f64,
        button: &str,
        click_count: u8,
        session_id: Option<String>,
    ) -> CdpCommand {
        CdpCommand {
            id: self.allocate_id(),
            method: "Input.dispatchMouseEvent".to_owned(),
            params: Some(serde_json::json!({
                "type": event_type,
                "x": x,
                "y": y,
                "button": button,
                "clickCount": click_count
            })),
            session_id,
        }
    }

    /// Serializes a command into its JSON WebSocket text payload.
    pub fn encode_command(command: &CdpCommand) -> Result<String> {
        Ok(serde_json::to_string(command)?)
    }

    /// Decodes an incoming CDP response or domain event JSON frame.
    pub fn decode_incoming(raw_json: &str) -> Result<CdpIncoming> {
        if raw_json.trim().is_empty() {
            return Err(BrowserSubagentError::Protocol(
                "received empty CDP frame".to_owned(),
            ));
        }
        Ok(serde_json::from_str(raw_json)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_commands_and_decodes_events() -> Result<()> {
        let proto = CdpProtocol::new();
        let cmd = proto.page_navigate("http://127.0.0.1:3000", Some("sess-1".to_owned()));
        assert_eq!(cmd.id, 1);
        let encoded = CdpProtocol::encode_command(&cmd)?;
        assert!(encoded.contains("Page.navigate"));

        let evt = CdpProtocol::decode_incoming(
            r#"{"method":"Page.loadEventFired","params":{"timestamp":42.5}}"#,
        )?;
        assert!(matches!(evt, CdpIncoming::Event { method, .. } if method == "Page.loadEventFired"));
        Ok(())
    }

    #[test]
    fn rejects_empty_cdp_frame() {
        assert!(CdpProtocol::decode_incoming("   ").is_err());
    }
}
