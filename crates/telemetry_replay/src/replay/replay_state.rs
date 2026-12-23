//! Module `telemetry_replay::replay::replay_state`.
//!
//! Domain responsibility: deterministic trace replay playback cursor, divergence
//! tally enforcement against `ReplayConfig`, and step-forward/breakpoint state.

use serde::{Deserialize, Serialize};

use crate::error::{Result, TelemetryReplayError};
use crate::recorder::recorder_types::TraceEventKind;
use crate::replay::replay_config::ReplayConfig;
use crate::replay::replay_types::ReplayMode;

/// Playback phase of an offline time-travel trace replay run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplayPhase {
    #[default]
    Ready,
    Stepping,
    PausedAtBreakpoint,
    AbortedOnDivergence,
    Completed,
}

/// Live state maintained during time-travel trace verification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayState {
    pub phase: ReplayPhase,
    pub mode: ReplayMode,
    pub total_events: usize,
    pub cursor_index: usize,
    pub divergences_recorded: usize,
    pub max_divergences: usize,
    pub break_on_kinds: Vec<TraceEventKind>,
}

impl ReplayState {
    /// Initializes replay cursor state from `config` for a trace of `total_events`.
    pub fn from_config(config: &ReplayConfig, total_events: usize) -> Self {
        Self {
            phase: if total_events == 0 {
                ReplayPhase::Completed
            } else {
                ReplayPhase::Ready
            },
            mode: config.mode,
            total_events,
            cursor_index: 0,
            divergences_recorded: 0,
            max_divergences: config.max_recorded_divergences,
            break_on_kinds: config.break_on_kinds.clone(),
        }
    }

    /// Advances the replay cursor by one event and pauses if `kind` matches a breakpoint.
    pub fn step_event(&mut self, kind: TraceEventKind, matched_baseline: bool) -> Result<ReplayPhase> {
        if matches!(
            self.phase,
            ReplayPhase::Completed | ReplayPhase::AbortedOnDivergence
        ) {
            return Err(TelemetryReplayError::InvalidState(
                "replay session is already in a terminal phase".to_owned(),
            ));
        }

        if !matched_baseline {
            self.divergences_recorded = self.divergences_recorded.saturating_add(1);
            if self.mode == ReplayMode::Strict || self.divergences_recorded > self.max_divergences {
                self.phase = ReplayPhase::AbortedOnDivergence;
                return Ok(self.phase);
            }
        }

        self.cursor_index = self.cursor_index.saturating_add(1);
        if self.cursor_index >= self.total_events {
            self.phase = ReplayPhase::Completed;
        } else if self.break_on_kinds.contains(&kind) {
            self.phase = ReplayPhase::PausedAtBreakpoint;
        } else {
            self.phase = ReplayPhase::Stepping;
        }
        Ok(self.phase)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strict_mode_aborts_on_divergence_and_breakpoints_pause() {
        let mut cfg = ReplayConfig::default();
        cfg.mode = ReplayMode::Tolerant;
        let mut st = ReplayState::from_config(&cfg, 3);
        assert_eq!(st.step_event(TraceEventKind::SessionStart, true).ok(), Some(ReplayPhase::Stepping));
        assert_eq!(
            st.step_event(TraceEventKind::ToolCall, true).ok(),
            Some(ReplayPhase::PausedAtBreakpoint)
        );
        assert_eq!(
            st.step_event(TraceEventKind::SessionEnd, true).ok(),
            Some(ReplayPhase::Completed)
        );

        let mut strict_cfg = ReplayConfig::default();
        strict_cfg.mode = ReplayMode::Strict;
        let mut strict_st = ReplayState::from_config(&strict_cfg, 2);
        assert_eq!(
            strict_st.step_event(TraceEventKind::LlmRequest, false).ok(),
            Some(ReplayPhase::AbortedOnDivergence)
        );
    }
}
