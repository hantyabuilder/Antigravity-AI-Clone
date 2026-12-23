//! PTY idle-output and interactive-prompt hang detector for autonomous terminal commands.

use serde::{Deserialize, Serialize};

/// Known interactive prompt patterns indicating a process awaits human input.
const INTERACTIVE_PROMPT_PATTERNS: &[&str] = &[
    "password:",
    "passphrase",
    "[y/n]",
    "(y/n)",
    "yes/no",
    "press enter to continue",
    "press any key",
    "overwrite?",
    "are you sure",
];

/// Verdict emitted when polling a running command for stalls or input blocks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HangVerdict {
    Healthy,
    AwaitingInteractiveInput { matched_prompt: String, idle_ms: u64 },
    OutputStalled { idle_ms: u64 },
}

/// Timeout thresholds configuring [`HangDetectorEngine`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HangDetectorConfig {
    /// Idle milliseconds after which a matching interactive prompt triggers escalation.
    pub prompt_idle_threshold_ms: u64,
    /// Idle milliseconds after which silence alone indicates a stall.
    pub stall_idle_threshold_ms: u64,
}

impl Default for HangDetectorConfig {
    fn default() -> Self {
        Self {
            prompt_idle_threshold_ms: 2_500,
            stall_idle_threshold_ms: 45_000,
        }
    }
}

/// Monitors recent PTY output tails and idle durations to catch hung sub-agent commands.
#[derive(Debug, Clone)]
pub struct HangDetectorEngine {
    config: HangDetectorConfig,
    recent_tail: String,
    last_output_ms: u64,
}

impl HangDetectorEngine {
    /// Creates a new detector using `config` and initial clock `start_ms`.
    #[must_use]
    pub fn new(config: HangDetectorConfig, start_ms: u64) -> Self {
        Self {
            config,
            recent_tail: String::new(),
            last_output_ms: start_ms,
        }
    }

    /// Records newly received output bytes and updates the last-activity timestamp.
    pub fn observe_output(&mut self, text: &str, now_ms: u64) {
        if text.is_empty() {
            return;
        }
        self.recent_tail.push_str(text);
        if self.recent_tail.len() > 512 {
            let mut cut = self.recent_tail.len() - 512;
            while cut < self.recent_tail.len() && !self.recent_tail.is_char_boundary(cut) {
                cut += 1;
            }
            self.recent_tail.drain(..cut);
        }
        self.last_output_ms = now_ms;
    }

    /// Evaluates whether the running process appears hung or waiting on stdin at `now_ms`.
    #[must_use]
    pub fn check(&self, now_ms: u64) -> HangVerdict {
        let idle_ms = now_ms.saturating_sub(self.last_output_ms);
        let tail_lower = self.recent_tail.to_ascii_lowercase();

        if idle_ms >= self.config.prompt_idle_threshold_ms {
            if let Some(pattern) = INTERACTIVE_PROMPT_PATTERNS
                .iter()
                .find(|p| tail_lower.contains(**p))
            {
                return HangVerdict::AwaitingInteractiveInput {
                    matched_prompt: (*pattern).to_owned(),
                    idle_ms,
                };
            }
        }

        if idle_ms >= self.config.stall_idle_threshold_ms {
            return HangVerdict::OutputStalled { idle_ms };
        }

        HangVerdict::Healthy
    }

    /// Resets tail buffer and timer for the next command execution.
    pub fn reset(&mut self, now_ms: u64) {
        self.recent_tail.clear();
        self.last_output_ms = now_ms;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_interactive_prompts_from_silent_stalls() {
        let mut detector = HangDetectorEngine::new(HangDetectorConfig::default(), 0);
        detector.observe_output("Proceed with overwrite? [y/N] ", 1000);
        assert_eq!(detector.check(2000), HangVerdict::Healthy);
        assert!(matches!(
            detector.check(4000),
            HangVerdict::AwaitingInteractiveInput { .. }
        ));

        detector.reset(5000);
        detector.observe_output("compiling...", 5000);
        assert!(matches!(
            detector.check(55_000),
            HangVerdict::OutputStalled { .. }
        ));
    }
}
