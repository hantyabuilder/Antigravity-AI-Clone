//! Module `terminal_pty::hang_detector::hang_detector_types`.
//!
//! Domain responsibility: interactive prompt rule descriptors, automated
//! escalation policies (`Ctrl-C`, auto-reply, notify, kill), watchdog
//! invariant validation, and PTY stall telemetry.

use serde::{Deserialize, Serialize};

use crate::error::{Result, TerminalPtyError};

/// Classification of terminal output suggesting a child process waits on stdin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PromptPatternKind {
    PasswordOrPassphrase,
    #[default]
    YesNoConfirmation,
    PagerPagination,
    ReplInput,
    CustomPattern,
}

/// Configurable matcher checking the trailing PTY output window for input prompts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptMatcherRule {
    pub id: String,
    pub kind: PromptPatternKind,
    pub pattern: String,
    pub case_sensitive: bool,
    pub auto_response: Option<String>,
}

impl PromptMatcherRule {
    /// Checks whether `tail` matches this prompt signature.
    #[must_use]
    pub fn matches_tail(&self, tail: &str) -> bool {
        if self.pattern.is_empty() {
            return false;
        }
        if self.case_sensitive {
            tail.contains(&self.pattern)
        } else {
            tail.to_ascii_lowercase()
                .contains(&self.pattern.to_ascii_lowercase())
        }
    }
}

/// Escalation step taken by the terminal supervisor when a command stalls.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HangEscalationAction {
    #[default]
    NotifyUser,
    SendInterruptCtrlC,
    SendAutoResponse(String),
    KillProcessTree,
}

/// Validated watchdog policy combining idle thresholds and escalation actions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WatchdogPolicy {
    pub prompt_idle_threshold_ms: u64,
    pub stall_idle_threshold_ms: u64,
    pub max_tail_bytes: usize,
    pub on_prompt: HangEscalationAction,
    pub on_stall: HangEscalationAction,
}

impl Default for WatchdogPolicy {
    fn default() -> Self {
        Self {
            prompt_idle_threshold_ms: 2_500,
            stall_idle_threshold_ms: 45_000,
            max_tail_bytes: 512,
            on_prompt: HangEscalationAction::NotifyUser,
            on_stall: HangEscalationAction::SendInterruptCtrlC,
        }
    }
}

impl WatchdogPolicy {
    /// Enforces positive bounds and ensures `stall_idle_threshold_ms >= prompt_idle_threshold_ms`.
    pub fn validate(&self) -> Result<()> {
        if self.prompt_idle_threshold_ms == 0 || self.max_tail_bytes == 0 {
            return Err(TerminalPtyError::InvalidState(
                "watchdog prompt_idle_threshold_ms and max_tail_bytes must be > 0".to_owned(),
            ));
        }
        if self.stall_idle_threshold_ms < self.prompt_idle_threshold_ms {
            return Err(TerminalPtyError::InvalidState(
                "stall_idle_threshold_ms must be >= prompt_idle_threshold_ms".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Cumulative runtime telemetry emitted by the PTY hang watchdog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PtyWatchdogMetrics {
    pub bytes_observed: u64,
    pub prompts_detected: u64,
    pub stalls_detected: u64,
    pub escalations_triggered: u64,
    pub longest_idle_ms: u64,
}

impl PtyWatchdogMetrics {
    /// Updates peak observed idle period monotonically.
    pub fn observe_idle(&mut self, idle_ms: u64) {
        self.longest_idle_ms = self.longest_idle_ms.max(idle_ms);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_watchdog_policy_bounds_and_prompt_matching() -> Result<()> {
        WatchdogPolicy::default().validate()?;

        let inverted = WatchdogPolicy {
            prompt_idle_threshold_ms: 10_000,
            stall_idle_threshold_ms: 5_000,
            ..WatchdogPolicy::default()
        };
        assert!(inverted.validate().is_err());

        let rule = PromptMatcherRule {
            id: "pager".to_owned(),
            kind: PromptPatternKind::PagerPagination,
            pattern: "--More--".to_owned(),
            case_sensitive: false,
            auto_response: Some("q".to_owned()),
        };
        assert!(rule.matches_tail("line 40\n--more-- "));
        assert!(!rule.matches_tail("compiling crate editor_core"));
        Ok(())
    }

    #[test]
    fn tracks_peak_idle_duration() {
        let mut metrics = PtyWatchdogMetrics::default();
        metrics.observe_idle(1_200);
        metrics.observe_idle(800);
        assert_eq!(metrics.longest_idle_ms, 1_200);
    }
}
