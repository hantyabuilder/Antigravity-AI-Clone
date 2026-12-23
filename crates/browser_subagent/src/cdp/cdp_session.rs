//! Module `browser_subagent::cdp::cdp_session`.
//!
//! Domain responsibility: Chrome DevTools Protocol multi-target flattened
//! session multiplexer tracking `target_id <-> session_id` bindings, pending
//! command correlation, and inbound event routing.

use crate::error::{BrowserSubagentError, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use tracing::debug;

/// Metadata stored for an attached CDP target session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AttachedTarget {
    pub target_id: String,
    pub session_id: String,
    pub target_type: String,
    pub url: String,
}

/// Outbound command encoded for CDP flattened session transport.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingCdpCommand {
    pub id: u64,
    pub session_id: Option<String>,
    pub method: String,
}

/// Classified inbound CDP message received from the browser WebSocket.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CdpInbound {
    Response {
        id: u64,
        session_id: Option<String>,
        method: Option<String>,
        result: Option<Value>,
        error: Option<Value>,
    },
    Event {
        session_id: Option<String>,
        method: String,
        params: Value,
    },
}

/// Manages attached CDP targets and correlates commands across flattened sessions.
#[derive(Debug, Clone)]
pub struct CdpSessionMux {
    next_id: u64,
    max_pending: usize,
    by_session: BTreeMap<String, AttachedTarget>,
    target_to_session: BTreeMap<String, String>,
    pending: BTreeMap<u64, PendingCdpCommand>,
}

impl CdpSessionMux {
    /// Creates a new CDP session multiplexer with a pending command cap.
    pub fn new(max_pending: usize) -> Result<Self> {
        if max_pending == 0 {
            return Err(BrowserSubagentError::InvalidState(
                "CDP max_pending must be greater than zero".to_owned(),
            ));
        }
        debug!(target: "browser_subagent", max_pending, "initialized CdpSessionMux");
        Ok(Self {
            next_id: 1,
            max_pending,
            by_session: BTreeMap::new(),
            target_to_session: BTreeMap::new(),
            pending: BTreeMap::new(),
        })
    }

    /// Registers an attached target session returned by `Target.attachToTarget`.
    pub fn attach_target(&mut self, target: AttachedTarget) -> Result<()> {
        if target.target_id.trim().is_empty() || target.session_id.trim().is_empty() {
            return Err(BrowserSubagentError::InvalidState(
                "CDP target_id and session_id must not be empty".to_owned(),
            ));
        }
        self.target_to_session
            .insert(target.target_id.clone(), target.session_id.clone());
        self.by_session.insert(target.session_id.clone(), target);
        Ok(())
    }

    /// Detaches a session and cancels any pending commands scoped to it.
    pub fn detach_session(&mut self, session_id: &str) -> Option<AttachedTarget> {
        let removed = self.by_session.remove(session_id)?;
        self.target_to_session.remove(&removed.target_id);
        self.pending
            .retain(|_, cmd| cmd.session_id.as_deref() != Some(session_id));
        Some(removed)
    }

    /// Encodes an outbound CDP command and records it in the correlation table.
    pub fn encode_command(
        &mut self,
        session_id: Option<&str>,
        method: &str,
        params: Value,
    ) -> Result<(u64, String)> {
        if self.pending.len() >= self.max_pending {
            return Err(BrowserSubagentError::InvalidState(format!(
                "CDP pending command limit reached ({})",
                self.max_pending
            )));
        }
        if let Some(sid) = session_id {
            if !self.by_session.contains_key(sid) {
                return Err(BrowserSubagentError::NotFound(format!(
                    "CDP session '{sid}' is not attached"
                )));
            }
        }
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        let mut msg = json!({
            "id": id,
            "method": method,
            "params": params,
        });
        if let Some(sid) = session_id {
            msg["sessionId"] = json!(sid);
        }
        self.pending.insert(
            id,
            PendingCdpCommand {
                id,
                session_id: session_id.map(str::to_owned),
                method: method.to_owned(),
            },
        );
        Ok((id, serde_json::to_string(&msg)?))
    }

    /// Parses and routes an inbound WebSocket JSON message.
    pub fn ingest_message(&mut self, raw_json: &str) -> Result<CdpInbound> {
        let val: Value = serde_json::from_str(raw_json)?;
        let session_id = val.get("sessionId").and_then(Value::as_str).map(str::to_owned);

        if let Some(id_val) = val.get("id") {
            let id = id_val.as_u64().ok_or_else(|| {
                BrowserSubagentError::Protocol("CDP response id must be numeric".to_owned())
            })?;
            let matched = self.pending.remove(&id);
            return Ok(CdpInbound::Response {
                id,
                session_id: session_id.or_else(|| matched.as_ref().and_then(|m| m.session_id.clone())),
                method: matched.map(|m| m.method),
                result: val.get("result").cloned(),
                error: val.get("error").cloned(),
            });
        }

        let method = val
            .get("method")
            .and_then(Value::as_str)
            .ok_or_else(|| {
                BrowserSubagentError::Protocol("CDP event missing 'method'".to_owned())
            })?
            .to_owned();
        Ok(CdpInbound::Event {
            session_id,
            method,
            params: val.get("params").cloned().unwrap_or(Value::Null),
        })
    }

    /// Looks up session ID for a known target ID.
    #[must_use]
    pub fn session_for_target(&self, target_id: &str) -> Option<&str> {
        self.target_to_session.get(target_id).map(String::as_str)
    }

    /// Number of in-flight commands awaiting replies.
    #[must_use]
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes_flattened_session_command_and_cleanup() -> Result<()> {
        let mut mux = CdpSessionMux::new(16)?;
        mux.attach_target(AttachedTarget {
            target_id: "t1".to_owned(),
            session_id: "s1".to_owned(),
            target_type: "page".to_owned(),
            url: "http://127.0.0.1:3000".to_owned(),
        })?;
        let (id, payload) = mux.encode_command(Some("s1"), "Page.reload", json!({}))?;
        assert!(payload.contains(r#""sessionId":"s1""#));
        assert_eq!(mux.pending_count(), 1);

        let reply = format!(r#"{{"id":{id},"sessionId":"s1","result":{{}}}}"#);
        let inbound = mux.ingest_message(&reply)?;
        assert!(matches!(
            inbound,
            CdpInbound::Response { id: rid, method: Some(ref m), .. } if rid == id && m == "Page.reload"
        ));
        assert_eq!(mux.pending_count(), 0);

        mux.encode_command(Some("s1"), "Runtime.enable", json!({}))?;
        assert_eq!(mux.pending_count(), 1);
        mux.detach_session("s1");
        assert_eq!(mux.pending_count(), 0);
        Ok(())
    }
}
