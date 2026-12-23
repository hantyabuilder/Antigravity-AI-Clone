//! Module `telemetry_replay::recorder::recorder_state`.
//!
//! Domain responsibility: flight-recorder capture status, monotonic span sequence
//! numbering, ring-buffer flush watermarks, and secret-redaction audit counters.

use serde::{Deserialize, Serialize};

use crate::error::{Result, TelemetryReplayError};
use crate::recorder::recorder_config::TraceCompressionLevel;

/// Recording lifecycle phase of a trace capture session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordingPhase {
    #[default]
    Idle,
    Recording,
    Flushing,
    Sealed,
}

/// Live runtime state maintained by the flight recorder ring buffer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecorderState {
    pub session_id: String,
    pub phase: RecordingPhase,
    pub compression: TraceCompressionLevel,
    pub next_sequence: u64,
    pub buffered_events: usize,
    pub ring_capacity: usize,
    pub dropped_events: u64,
    pub redacted_secrets_count: u64,
}

impl RecorderState {
    /// Initializes an active flight-recorder state for `session_id`.
    pub fn start(
        session_id: impl Into<String>,
        ring_capacity: usize,
        compression: TraceCompressionLevel,
    ) -> Result<Self> {
        let id = session_id.into();
        if id.trim().is_empty() {
            return Err(TelemetryReplayError::InvalidState(
                "recorder session_id must not be empty".to_owned(),
            ));
        }
        if ring_capacity == 0 {
            return Err(TelemetryReplayError::InvalidState(
                "recorder ring_capacity must be >= 1".to_owned(),
            ));
        }
        Ok(Self {
            session_id: id,
            phase: RecordingPhase::Recording,
            compression,
            next_sequence: 1,
            buffered_events: 0,
            ring_capacity,
            dropped_events: 0,
            redacted_secrets_count: 0,
        })
    }

    /// Allocates the next trace sequence number and tracks ring-buffer pressure.
    pub fn record_event(&mut self, secrets_redacted: u64) -> Result<u64> {
        if self.phase != RecordingPhase::Recording {
            return Err(TelemetryReplayError::InvalidState(
                "flight recorder is not in Recording phase".to_owned(),
            ));
        }
        let seq = self.next_sequence;
        self.next_sequence = self.next_sequence.saturating_add(1);
        self.redacted_secrets_count = self
            .redacted_secrets_count
            .saturating_add(secrets_redacted);
        if self.buffered_events >= self.ring_capacity {
            self.dropped_events = self.dropped_events.saturating_add(1);
        } else {
            self.buffered_events = self.buffered_events.saturating_add(1);
        }
        Ok(seq)
    }

    /// Marks `flushed_count` events persisted to compressed zstd archive.
    pub fn mark_flushed(&mut self, flushed_count: usize) {
        self.buffered_events = self.buffered_events.saturating_sub(flushed_count);
    }

    /// Seals the trace log so no further events are appended.
    pub fn seal(&mut self) {
        self.phase = RecordingPhase::Sealed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_sequence_ring_drops_and_redaction_totals() {
        let mut st = RecorderState::start("trace-01", 2, TraceCompressionLevel::Balanced).ok();
        assert!(st.is_some());
        if let Some(ref mut state) = st {
            assert_eq!(state.record_event(1).ok(), Some(1));
            assert_eq!(state.record_event(0).ok(), Some(2));
            assert_eq!(state.record_event(2).ok(), Some(3));
            assert_eq!(state.dropped_events, 1);
            assert_eq!(state.redacted_secrets_count, 3);
            state.mark_flushed(2);
            assert_eq!(state.buffered_events, 0);
            state.seal();
            assert!(state.record_event(0).is_err());
        }
    }
}
