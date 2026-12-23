//! Module `telemetry_replay::recorder::recorder_types`.
//!
//! Domain responsibility: deterministic trace envelope schema, span
//! correlation metadata, payload hashing, and recording summary statistics.

use crate::error::{Result, TelemetryReplayError};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Semantic category of an event captured in an agent execution trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum TraceEventKind {
    SessionStart,
    LlmRequest,
    LlmResponse,
    ToolCall,
    ToolResult,
    FileEdit,
    Diagnostic,
    Checkpoint,
    SessionEnd,
}

/// Immutable trace record written sequentially to a compressed session log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TraceEnvelope {
    pub sequence: u64,
    pub timestamp_ms: u64,
    pub span_id: String,
    pub parent_span_id: Option<String>,
    pub kind: TraceEventKind,
    pub payload_hash: u64,
    pub payload: Value,
    pub redacted: bool,
}

impl TraceEnvelope {
    /// Constructs a validated trace envelope and computes a deterministic payload hash.
    pub fn new(
        sequence: u64,
        timestamp_ms: u64,
        span_id: impl Into<String>,
        parent_span_id: Option<String>,
        kind: TraceEventKind,
        payload: Value,
        redacted: bool,
    ) -> Result<Self> {
        let span = span_id.into();
        if span.trim().is_empty() {
            return Err(TelemetryReplayError::InvalidState(
                "trace span_id must not be empty".to_owned(),
            ));
        }
        let encoded = serde_json::to_vec(&payload)?;
        let payload_hash = fnv1a_64(&encoded);
        Ok(Self {
            sequence,
            timestamp_ms,
            span_id: span,
            parent_span_id,
            kind,
            payload_hash,
            payload,
            redacted,
        })
    }

    /// Recomputes and verifies that the payload hash still matches `payload`.
    pub fn verify_integrity(&self) -> Result<bool> {
        let encoded = serde_json::to_vec(&self.payload)?;
        Ok(fnv1a_64(&encoded) == self.payload_hash)
    }
}

/// Metadata header emitted at the start of every recorded trace archive.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordingHeader {
    pub schema_version: u32,
    pub session_id: String,
    pub workspace_root: String,
    pub started_at_ms: u64,
    pub labels: BTreeMap<String, String>,
}

impl RecordingHeader {
    /// Current trace archive schema version.
    pub const CURRENT_VERSION: u32 = 1;

    /// Builds a new header stamped with [`Self::CURRENT_VERSION`].
    pub fn new(
        session_id: impl Into<String>,
        workspace_root: impl Into<String>,
        started_at_ms: u64,
    ) -> Result<Self> {
        let sid = session_id.into();
        if sid.trim().is_empty() {
            return Err(TelemetryReplayError::InvalidState(
                "recording session_id must not be empty".to_owned(),
            ));
        }
        Ok(Self {
            schema_version: Self::CURRENT_VERSION,
            session_id: sid,
            workspace_root: workspace_root.into(),
            started_at_ms,
            labels: BTreeMap::new(),
        })
    }
}

/// Aggregate event distribution computed for a recorded trace session.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TraceStats {
    pub total_events: u64,
    pub redacted_events: u64,
    pub first_timestamp_ms: Option<u64>,
    pub last_timestamp_ms: Option<u64>,
    pub counts_by_kind: BTreeMap<TraceEventKind, u64>,
}

impl TraceStats {
    /// Incorporates an envelope into the running summary counters.
    pub fn observe(&mut self, env: &TraceEnvelope) {
        self.total_events = self.total_events.saturating_add(1);
        if env.redacted {
            self.redacted_events = self.redacted_events.saturating_add(1);
        }
        self.first_timestamp_ms = Some(
            self.first_timestamp_ms
                .map_or(env.timestamp_ms, |t| t.min(env.timestamp_ms)),
        );
        self.last_timestamp_ms = Some(
            self.last_timestamp_ms
                .map_or(env.timestamp_ms, |t| t.max(env.timestamp_ms)),
        );
        let entry = self.counts_by_kind.entry(env.kind).or_insert(0);
        *entry = entry.saturating_add(1);
    }

    /// Elapsed session span in milliseconds.
    #[must_use]
    pub fn duration_ms(&self) -> u64 {
        match (self.first_timestamp_ms, self.last_timestamp_ms) {
            (Some(start), Some(end)) => end.saturating_sub(start),
            _ => 0,
        }
    }
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn envelope_integrity_and_stats_work() -> Result<()> {
        let env = TraceEnvelope::new(
            1,
            100,
            "span-1",
            None,
            TraceEventKind::ToolCall,
            json!({"tool": "read_file"}),
            true,
        )?;
        assert!(env.verify_integrity()?);

        let mut stats = TraceStats::default();
        stats.observe(&env);
        let env2 = TraceEnvelope::new(
            2,
            250,
            "span-1",
            None,
            TraceEventKind::ToolResult,
            json!({"ok": true}),
            false,
        )?;
        stats.observe(&env2);
        assert_eq!(stats.total_events, 2);
        assert_eq!(stats.redacted_events, 1);
        assert_eq!(stats.duration_ms(), 150);
        Ok(())
    }
}
