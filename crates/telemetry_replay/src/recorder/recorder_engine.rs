//! Deterministic Zstd-compressed session trace recorder for replay and evaluation.

use std::io::Cursor;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{Result, TelemetryReplayError};

/// Categorizes events persisted inside an agent session trace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraceEventKind {
    UserPrompt,
    ModelRequest,
    ModelResponse,
    ToolCall,
    ToolResult,
    FileEdit,
    Diagnostic,
    Checkpoint,
}

/// Single deterministic event record encoded inside a Zstd trace archive.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TraceFrame {
    pub sequence: u64,
    pub timestamp_ms: u64,
    pub kind: TraceEventKind,
    pub actor: String,
    pub payload: serde_json::Value,
}

/// Header + frame list serialized into compressed trace archives.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TraceArchive {
    pub session_id: String,
    pub format_version: u16,
    pub frame_count: usize,
    pub frames: Vec<TraceFrame>,
}

/// In-memory recorder buffering deterministic session events for Zstd persistence.
#[derive(Debug)]
pub struct RecorderEngine {
    session_id: String,
    compression_level: i32,
    next_sequence: u64,
    frames: Vec<TraceFrame>,
}

impl RecorderEngine {
    /// Creates a new trace recorder using Zstd level `1..=22` (clamped).
    #[must_use]
    pub fn new(session_id: impl Into<String>, compression_level: i32) -> Self {
        Self {
            session_id: session_id.into(),
            compression_level: compression_level.clamp(1, 22),
            next_sequence: 1,
            frames: Vec::new(),
        }
    }

    /// Appends a sequenced event frame to the session trace.
    pub fn record(
        &mut self,
        kind: TraceEventKind,
        actor: impl Into<String>,
        payload: serde_json::Value,
    ) -> u64 {
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.saturating_add(1);
        let timestamp_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_millis() as u64);

        self.frames.push(TraceFrame {
            sequence,
            timestamp_ms,
            kind,
            actor: actor.into(),
            payload,
        });
        sequence
    }

    /// Returns the number of frames captured in this session.
    #[must_use]
    pub fn len(&self) -> usize {
        self.frames.len()
    }

    /// Returns true if no frames have been recorded yet.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// Encodes all recorded frames into a Zstd-compressed binary archive.
    pub fn encode_zstd(&self) -> Result<Vec<u8>> {
        let archive = TraceArchive {
            session_id: self.session_id.clone(),
            format_version: 1,
            frame_count: self.frames.len(),
            frames: self.frames.clone(),
        };
        let json_bytes = serde_json::to_vec(&archive)?;
        let compressed = zstd::encode_all(Cursor::new(json_bytes), self.compression_level)
            .map_err(TelemetryReplayError::Io)?;
        Ok(compressed)
    }

    /// Decodes a Zstd-compressed binary archive and validates sequence integrity.
    pub fn decode_zstd(compressed: &[u8]) -> Result<TraceArchive> {
        if compressed.is_empty() {
            return Err(TelemetryReplayError::InvalidState(
                "trace archive payload cannot be empty".to_owned(),
            ));
        }
        let raw = zstd::decode_all(Cursor::new(compressed)).map_err(TelemetryReplayError::Io)?;
        let archive: TraceArchive = serde_json::from_slice(&raw)?;
        if archive.frame_count != archive.frames.len() {
            return Err(TelemetryReplayError::Protocol(format!(
                "trace frame_count mismatch: header={}, actual={}",
                archive.frame_count,
                archive.frames.len()
            )));
        }
        Ok(archive)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_zstd_trace_archive() -> Result<()> {
        let mut recorder = RecorderEngine::new("eval-run-01", 3);
        recorder.record(
            TraceEventKind::UserPrompt,
            "user",
            serde_json::json!({ "text": "Fix rope UTF-8 boundary" }),
        );
        recorder.record(
            TraceEventKind::ToolCall,
            "coder",
            serde_json::json!({ "tool": "cargo_test" }),
        );

        let compressed = recorder.encode_zstd()?;
        assert!(!compressed.is_empty());

        let decoded = RecorderEngine::decode_zstd(&compressed)?;
        assert_eq!(decoded.session_id, "eval-run-01");
        assert_eq!(decoded.frame_count, 2);
        assert_eq!(decoded.frames[0].sequence, 1);
        assert_eq!(decoded.frames[1].sequence, 2);
        Ok(())
    }
}
