//! Module `telemetry_replay::replay::replay_types`.
//!
//! Domain responsibility: time-travel replay modes, cursor tracking,
//! expected-vs-actual divergence records, and aggregate replay summaries.

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Strictness applied when replaying recorded events against a build.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReplayMode {
    /// Abort immediately on the first payload or kind mismatch.
    Strict,
    /// Collect all divergences while continuing through the trace.
    Tolerant,
    /// Walk the trace to validate timing and sequence order without assertions.
    DryRun,
}

/// Reason a replayed event diverged from the recorded baseline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DivergenceKind {
    KindMismatch,
    HashMismatch,
    MissingEvent,
    UnexpectedEvent,
    TimingBudgetExceeded,
}

/// Detailed mismatch emitted when replay output differs from the trace.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplayDivergence {
    pub sequence: u64,
    pub kind: DivergenceKind,
    pub message: String,
    pub expected: Option<Value>,
    pub actual: Option<Value>,
}

/// Bookmark enabling instant rewind/fast-forward inside a trace session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayBookmark {
    pub name: String,
    pub sequence: u64,
    pub timestamp_ms: u64,
}

/// Mutable cursor tracking current playback position inside a trace.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ReplayCursor {
    pub index: usize,
    pub last_sequence: u64,
    pub total_events: usize,
    pub paused: bool,
}

impl ReplayCursor {
    /// Creates a new cursor positioned before the first event.
    #[must_use]
    pub fn new(total_events: usize) -> Self {
        Self {
            index: 0,
            last_sequence: 0,
            total_events,
            paused: false,
        }
    }

    /// Returns true when all events in the trace have been consumed.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.index >= self.total_events
    }

    /// Progress ratio in `[0.0, 1.0]`.
    #[must_use]
    pub fn progress(&self) -> f64 {
        if self.total_events == 0 {
            1.0
        } else {
            ((self.index.min(self.total_events)) as f64) / (self.total_events as f64)
        }
    }
}

/// Summary report returned after completing a replay verification run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReplaySummary {
    pub session_id: String,
    pub mode: ReplayMode,
    pub events_checked: u64,
    pub events_matched: u64,
    pub divergences: Vec<ReplayDivergence>,
    pub elapsed_ms: u64,
}

impl ReplaySummary {
    /// True if zero divergences occurred during replay.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.divergences.is_empty()
    }

    /// Ratio of matched events to checked events in `[0.0, 1.0]`.
    #[must_use]
    pub fn match_rate(&self) -> f64 {
        if self.events_checked == 0 {
            1.0
        } else {
            (self.events_matched as f64) / (self.events_checked as f64)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_and_summary_ratios_are_bounded() {
        let mut cursor = ReplayCursor::new(4);
        assert_eq!(cursor.progress(), 0.0);
        cursor.index = 2;
        assert_eq!(cursor.progress(), 0.5);
        cursor.index = 4;
        assert!(cursor.is_finished());

        let summary = ReplaySummary {
            session_id: "s1".to_owned(),
            mode: ReplayMode::Tolerant,
            events_checked: 4,
            events_matched: 3,
            divergences: vec![ReplayDivergence {
                sequence: 3,
                kind: DivergenceKind::HashMismatch,
                message: "payload changed".to_owned(),
                expected: None,
                actual: None,
            }],
            elapsed_ms: 120,
        };
        assert!(!summary.is_clean());
        assert_eq!(summary.match_rate(), 0.75);
    }
}
