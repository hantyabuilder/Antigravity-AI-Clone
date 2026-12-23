//! Module `telemetry_replay::replay::replay_config`.
//!
//! Domain responsibility: time-travel trace replay strictness configuration,
//! timing slack tolerance, divergence caps, and breakpoint filters.

use serde::{Deserialize, Serialize};

use crate::error::{Result, TelemetryReplayError};
use crate::recorder::recorder_types::TraceEventKind;
use crate::replay::replay_types::ReplayMode;

/// Configuration governing deterministic trace verification and time-travel debugging.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplayConfig {
    pub mode: ReplayMode,
    pub max_recorded_divergences: usize,
    pub timing_slack_ms: u64,
    pub verify_payload_hashes: bool,
    pub break_on_kinds: Vec<TraceEventKind>,
}

impl Default for ReplayConfig {
    fn default() -> Self {
        Self {
            mode: ReplayMode::Tolerant,
            max_recorded_divergences: 100,
            timing_slack_ms: 500,
            verify_payload_hashes: true,
            break_on_kinds: vec![TraceEventKind::ToolCall, TraceEventKind::FileEdit],
        }
    }
}

impl ReplayConfig {
    /// Strict CI preset that aborts on the very first payload or kind divergence.
    #[must_use]
    pub fn strict_ci() -> Self {
        Self {
            mode: ReplayMode::Strict,
            max_recorded_divergences: 1,
            timing_slack_ms: 250,
            verify_payload_hashes: true,
            break_on_kinds: Vec::new(),
        }
    }

    /// Validates divergence cap and hash-verification invariants.
    pub fn validate(&self) -> Result<()> {
        if self.max_recorded_divergences == 0 {
            return Err(TelemetryReplayError::InvalidState(
                "max_recorded_divergences must be greater than zero".to_owned(),
            ));
        }
        if self.mode == ReplayMode::Strict && !self.verify_payload_hashes {
            return Err(TelemetryReplayError::InvalidState(
                "ReplayMode::Strict requires verify_payload_hashes = true".to_owned(),
            ));
        }
        Ok(())
    }

    /// Returns `true` when stepping onto `kind` should pause interactive replay.
    #[must_use]
    pub fn should_break_on(&self, kind: TraceEventKind) -> bool {
        self.break_on_kinds.contains(&kind)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_replay_presets_and_breakpoints() -> Result<()> {
        let cfg = ReplayConfig::default();
        cfg.validate()?;
        assert!(cfg.should_break_on(TraceEventKind::ToolCall));
        assert!(!cfg.should_break_on(TraceEventKind::SessionStart));

        let mut bad = ReplayConfig::strict_ci();
        bad.verify_payload_hashes = false;
        assert!(bad.validate().is_err());
        Ok(())
    }
}
