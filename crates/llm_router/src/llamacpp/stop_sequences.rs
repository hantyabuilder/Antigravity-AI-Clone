//! Module `llm_router::llamacpp::stop_sequences`.
//!
//! Domain responsibility: streaming stop-sequence detector holding back
//! longest possible partial suffix matches so end-of-turn markers (`<|im_end|>`,
//! `</s>`, ```) are cleanly stripped without leaking partial delimiters to the UI.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{LlmRouterError, Result};

/// Output emitted for each incoming text delta pushed through [`StopSequenceFilter`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StopFilterStep {
    /// Clean text safe to forward immediately to UI/subscribers.
    pub emit_text: String,
    /// Matched stop sequence if generation must terminate on this chunk.
    pub matched_stop: Option<String>,
}

/// Streaming multi-pattern stop-sequence matcher with UTF-8-safe suffix holdback.
#[derive(Debug, Clone)]
pub struct StopSequenceFilter {
    stops: Vec<String>,
    max_stop_bytes: usize,
    pending: String,
    stopped: bool,
}

impl StopSequenceFilter {
    /// Constructs a filter over non-empty `stops` strings.
    pub fn new(stops: Vec<String>) -> Result<Self> {
        let mut clean = Vec::new();
        let mut max_stop_bytes = 0usize;
        for s in stops {
            if s.is_empty() {
                return Err(LlmRouterError::InvalidState(
                    "stop sequence cannot be empty".to_owned(),
                ));
            }
            max_stop_bytes = max_stop_bytes.max(s.len());
            if !clean.contains(&s) {
                clean.push(s);
            }
        }
        Ok(Self {
            stops: clean,
            max_stop_bytes,
            pending: String::new(),
            stopped: false,
        })
    }

    /// Feeds a streamed `delta` and returns clean prefix text plus any matched stop marker.
    pub fn push_delta(&mut self, delta: &str) -> StopFilterStep {
        if self.stopped {
            return StopFilterStep {
                emit_text: String::new(),
                matched_stop: None,
            };
        }
        if self.stops.is_empty() {
            return StopFilterStep {
                emit_text: delta.to_owned(),
                matched_stop: None,
            };
        }

        self.pending.push_str(delta);

        // Locate earliest full match of any stop sequence inside pending.
        let mut earliest: Option<(usize, &str)> = None;
        for stop in &self.stops {
            if let Some(pos) = self.pending.find(stop.as_str()) {
                let replace = match earliest {
                    Some((best_pos, _)) => pos < best_pos,
                    None => true,
                };
                if replace {
                    earliest = Some((pos, stop.as_str()));
                }
            }
        }

        if let Some((pos, matched)) = earliest {
            let emit_text = self.pending[..pos].to_owned();
            let stop_owned = matched.to_owned();
            self.pending.clear();
            self.stopped = true;
            debug!(
                target: "llm_router",
                stop = %stop_owned,
                "matched streaming stop sequence"
            );
            return StopFilterStep {
                emit_text,
                matched_stop: Some(stop_owned),
            };
        }

        // Hold back up to `max_stop_bytes - 1` (or longest suffix matching a stop prefix).
        let holdback = self.longest_partial_prefix_len();
        let safe_end = self.pending.len().saturating_sub(holdback);
        let mut split_idx = safe_end;
        while split_idx > 0 && !self.pending.is_char_boundary(split_idx) {
            split_idx -= 1;
        }
        let emit_text = self.pending[..split_idx].to_owned();
        self.pending.drain(..split_idx);
        StopFilterStep {
            emit_text,
            matched_stop: None,
        }
    }

    /// Flushes remaining buffered text when the stream finishes without hitting a stop marker.
    pub fn finish(&mut self) -> String {
        if self.stopped {
            self.pending.clear();
            return String::new();
        }
        std::mem::take(&mut self.pending)
    }

    /// Returns `true` if a full stop sequence already halted output.
    #[must_use]
    pub const fn is_stopped(&self) -> bool {
        self.stopped
    }

    fn longest_partial_prefix_len(&self) -> usize {
        let mut best = 0usize;
        let window_start = self
            .pending
            .len()
            .saturating_sub(self.max_stop_bytes.saturating_sub(1));
        for (idx, _) in self.pending.char_indices() {
            if idx < window_start {
                continue;
            }
            let suffix = &self.pending[idx..];
            if self.stops.iter().any(|s| s.starts_with(suffix)) {
                best = best.max(suffix.len());
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holds_back_split_stop_sequence_and_strips_on_completion() -> Result<()> {
        let mut filter = StopSequenceFilter::new(vec!["<|im_end|>".to_owned()])?;
        let s1 = filter.push_delta("hello <|im");
        assert_eq!(s1.emit_text, "hello ");
        assert!(s1.matched_stop.is_none());

        let s2 = filter.push_delta("_end|>extra");
        assert_eq!(s2.emit_text, "");
        assert_eq!(s2.matched_stop.as_deref(), Some("<|im_end|>"));
        assert!(filter.is_stopped());
        assert_eq!(filter.finish(), "");
        Ok(())
    }
}
