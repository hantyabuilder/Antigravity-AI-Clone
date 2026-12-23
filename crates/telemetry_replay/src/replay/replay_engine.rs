//! Deterministic time-travel replay engine over recorded [`TraceArchive`] frames.

use serde::{Deserialize, Serialize};

use crate::error::{Result, TelemetryReplayError};
use crate::recorder::recorder_engine::{TraceArchive, TraceEventKind, TraceFrame};

/// Single discrepancy discovered when comparing a baseline trace against a replay run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayMismatch {
    pub sequence: u64,
    pub field: String,
    pub expected: String,
    pub actual: String,
}

/// Aggregated parity report returned by [`ReplayEngine::diff_against`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayDiff {
    pub matched_frames: usize,
    pub mismatches: Vec<ReplayMismatch>,
}

impl ReplayDiff {
    /// Returns true if the replay reproduced the baseline trace deterministically.
    #[must_use]
    pub fn is_exact_match(&self) -> bool {
        self.mismatches.is_empty()
    }
}

/// Cursor-based playback controller supporting step forward/back, seek, filtering, and diffing.
#[derive(Debug, Clone)]
pub struct ReplayEngine {
    archive: TraceArchive,
    cursor: usize,
}

impl ReplayEngine {
    /// Loads a decoded trace archive positioned at frame index `0`.
    #[must_use]
    pub fn new(archive: TraceArchive) -> Self {
        Self { archive, cursor: 0 }
    }

    /// Returns the currently focused trace frame, if available.
    #[must_use]
    pub fn current(&self) -> Option<&TraceFrame> {
        self.archive.frames.get(self.cursor)
    }

    /// Steps forward one frame, clamping at the end of the archive.
    pub fn step_forward(&mut self) -> Option<&TraceFrame> {
        if self.cursor + 1 < self.archive.frames.len() {
            self.cursor += 1;
        }
        self.current()
    }

    /// Steps backward one frame, clamping at index `0`.
    pub fn step_backward(&mut self) -> Option<&TraceFrame> {
        self.cursor = self.cursor.saturating_sub(1);
        self.current()
    }

    /// Seeks directly to the first frame matching `sequence`.
    pub fn seek_sequence(&mut self, sequence: u64) -> Result<&TraceFrame> {
        let pos = self
            .archive
            .frames
            .iter()
            .position(|f| f.sequence == sequence)
            .ok_or_else(|| {
                TelemetryReplayError::NotFound(format!("trace sequence {sequence} not found"))
            })?;
        self.cursor = pos;
        self.current().ok_or_else(|| {
            TelemetryReplayError::InvalidState("seek cursor out of bounds".to_owned())
        })
    }

    /// Filters frames matching an optional actor name and/or event kind.
    #[must_use]
    pub fn filter(&self, actor: Option<&str>, kind: Option<TraceEventKind>) -> Vec<&TraceFrame> {
        self.archive
            .frames
            .iter()
            .filter(|f| actor.is_none_or(|a| f.actor == a))
            .filter(|f| kind.is_none_or(|k| f.kind == k))
            .collect()
    }

    /// Compares this trace against another archive ignoring wall-clock timestamps.
    #[must_use]
    pub fn diff_against(&self, candidate: &TraceArchive) -> ReplayDiff {
        let mut matched_frames = 0usize;
        let mut mismatches = Vec::new();
        let common = self.archive.frames.len().min(candidate.frames.len());

        for idx in 0..common {
            let expected = &self.archive.frames[idx];
            let actual = &candidate.frames[idx];
            if expected.kind != actual.kind {
                mismatches.push(ReplayMismatch {
                    sequence: expected.sequence,
                    field: "kind".to_owned(),
                    expected: format!("{:?}", expected.kind),
                    actual: format!("{:?}", actual.kind),
                });
            } else if expected.actor != actual.actor {
                mismatches.push(ReplayMismatch {
                    sequence: expected.sequence,
                    field: "actor".to_owned(),
                    expected: expected.actor.clone(),
                    actual: actual.actor.clone(),
                });
            } else if expected.payload != actual.payload {
                mismatches.push(ReplayMismatch {
                    sequence: expected.sequence,
                    field: "payload".to_owned(),
                    expected: expected.payload.to_string(),
                    actual: actual.payload.to_string(),
                });
            } else {
                matched_frames += 1;
            }
        }

        if self.archive.frames.len() != candidate.frames.len() {
            mismatches.push(ReplayMismatch {
                sequence: common as u64 + 1,
                field: "frame_count".to_owned(),
                expected: self.archive.frames.len().to_string(),
                actual: candidate.frames.len().to_string(),
            });
        }

        ReplayDiff {
            matched_frames,
            mismatches,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recorder::recorder_engine::RecorderEngine;

    #[test]
    fn steps_seeks_and_diffs_deterministic_traces() -> Result<()> {
        let mut base_rec = RecorderEngine::new("s1", 3);
        base_rec.record(TraceEventKind::UserPrompt, "user", serde_json::json!({"q":"hi"}));
        base_rec.record(TraceEventKind::ToolCall, "coder", serde_json::json!({"t":"diff"}));
        let base_archive = RecorderEngine::decode_zstd(&base_rec.encode_zstd()?)?;

        let mut engine = ReplayEngine::new(base_archive.clone());
        assert_eq!(engine.seek_sequence(2)?.actor, "coder");
        assert_eq!(engine.step_backward().map(|f| f.sequence), Some(1));
        assert!(engine.diff_against(&base_archive).is_exact_match());
        Ok(())
    }
}
