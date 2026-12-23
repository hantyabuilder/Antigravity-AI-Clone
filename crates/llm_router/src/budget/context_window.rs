//! Module `llm_router::budget::context_window`.
//!
//! Domain responsibility: model context-window accounting, output reserve
//! sizing, safety margin checks, and overflow measurement before dispatch.

use crate::error::{LlmRouterError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Semantic bucket describing what portion of a prompt consumes tokens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SegmentCategory {
    SystemPrompt,
    RepoMapAndContext,
    ToolDefinitions,
    ConversationHistory,
    CurrentTurn,
}

/// Measured or estimated token usage for a single prompt section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextSegment {
    pub id: String,
    pub category: SegmentCategory,
    pub tokens: u32,
    pub pinned: bool,
}

/// Capacity envelope derived from a model's context window and completion budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextWindowSpec {
    pub total_window_tokens: u32,
    pub reserved_output_tokens: u32,
    pub safety_margin_tokens: u32,
    pub warning_percent: u8,
}

impl ContextWindowSpec {
    /// Creates a validated context-window envelope.
    pub fn new(
        total_window_tokens: u32,
        reserved_output_tokens: u32,
        safety_margin_tokens: u32,
        warning_percent: u8,
    ) -> Result<Self> {
        let reserved = reserved_output_tokens.saturating_add(safety_margin_tokens);
        if total_window_tokens == 0 || reserved >= total_window_tokens {
            return Err(LlmRouterError::InvalidState(
                "reserved output + safety margin must be strictly smaller than total_window_tokens"
                    .to_owned(),
            ));
        }
        if warning_percent == 0 || warning_percent > 100 {
            return Err(LlmRouterError::InvalidState(
                "warning_percent must be within 1..=100".to_owned(),
            ));
        }
        Ok(Self {
            total_window_tokens,
            reserved_output_tokens,
            safety_margin_tokens,
            warning_percent,
        })
    }

    /// Maximum input tokens available after output reserve and safety margin.
    #[must_use]
    pub fn usable_input_tokens(&self) -> u32 {
        self.total_window_tokens
            .saturating_sub(self.reserved_output_tokens)
            .saturating_sub(self.safety_margin_tokens)
    }
}

/// Immutable evaluation report produced by [`ContextWindowTracker::evaluate`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextWindowReport {
    pub usable_input_tokens: u32,
    pub allocated_input_tokens: u32,
    pub pinned_tokens: u32,
    pub remaining_input_tokens: u32,
    pub overflow_tokens: u32,
    pub utilization_percent: u8,
    pub warning_triggered: bool,
}

impl ContextWindowReport {
    /// Returns `true` when input segments fit inside the usable context window.
    #[must_use]
    pub fn fits(&self) -> bool {
        self.overflow_tokens == 0
    }
}

/// Stateful accumulator measuring prompt segment pressure against a [`ContextWindowSpec`].
#[derive(Debug, Clone)]
pub struct ContextWindowTracker {
    spec: ContextWindowSpec,
    segments: Vec<ContextSegment>,
}

impl ContextWindowTracker {
    /// Initializes a tracker bound to `spec`.
    #[must_use]
    pub fn new(spec: ContextWindowSpec) -> Self {
        Self {
            spec,
            segments: Vec::new(),
        }
    }

    /// Estimates token count conservatively for mixed ASCII/code and Unicode text.
    #[must_use]
    pub fn estimate_text_tokens(text: &str) -> u32 {
        if text.is_empty() {
            return 0;
        }
        let mut weighted_units = 0usize;
        for ch in text.chars() {
            if ch.is_ascii() {
                weighted_units += 1;
            } else {
                weighted_units += 3;
            }
        }
        // ~3.5 ASCII chars per token is safer for dense code tokens.
        let est = ((weighted_units * 2) + 6) / 7;
        u32::try_from(est.max(1)).unwrap_or(u32::MAX)
    }

    /// Appends a segment using an explicit token measurement.
    pub fn push_segment(&mut self, segment: ContextSegment) {
        self.segments.push(segment);
    }

    /// Appends a text segment, computing its conservative token estimate automatically.
    pub fn push_text(
        &mut self,
        id: impl Into<String>,
        category: SegmentCategory,
        text: &str,
        pinned: bool,
    ) {
        let tokens = Self::estimate_text_tokens(text);
        self.segments.push(ContextSegment {
            id: id.into(),
            category,
            tokens,
            pinned,
        });
    }

    /// Summarizes window occupancy, overflow, and warning thresholds.
    #[must_use]
    pub fn evaluate(&self) -> ContextWindowReport {
        let usable = self.spec.usable_input_tokens();
        let allocated: u32 = self
            .segments
            .iter()
            .fold(0u32, |acc, s| acc.saturating_add(s.tokens));
        let pinned: u32 = self
            .segments
            .iter()
            .filter(|s| s.pinned)
            .fold(0u32, |acc, s| acc.saturating_add(s.tokens));

        let remaining = usable.saturating_sub(allocated);
        let overflow = allocated.saturating_sub(usable);
        let util_pct = if usable == 0 {
            100
        } else {
            let pct = (u64::from(allocated) * 100) / u64::from(usable);
            u8::try_from(pct.min(100)).unwrap_or(100)
        };
        let warning_triggered = util_pct >= self.spec.warning_percent || overflow > 0;

        debug!(
            target: "llm_router",
            usable,
            allocated,
            overflow,
            util_pct,
            "evaluated context window budget"
        );
        ContextWindowReport {
            usable_input_tokens: usable,
            allocated_input_tokens: allocated,
            pinned_tokens: pinned,
            remaining_input_tokens: remaining,
            overflow_tokens: overflow,
            utilization_percent: util_pct,
            warning_triggered,
        }
    }

    /// Returns a slice of accumulated segments.
    #[must_use]
    pub fn segments(&self) -> &[ContextSegment] {
        &self.segments
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_usable_capacity_warning_and_overflow() -> Result<()> {
        let spec = ContextWindowSpec::new(10_000, 1_500, 500, 80)?;
        assert_eq!(spec.usable_input_tokens(), 8_000);

        let mut tracker = ContextWindowTracker::new(spec);
        tracker.push_segment(ContextSegment {
            id: "sys".to_owned(),
            category: SegmentCategory::SystemPrompt,
            tokens: 2_000,
            pinned: true,
        });
        tracker.push_segment(ContextSegment {
            id: "repo".to_owned(),
            category: SegmentCategory::RepoMapAndContext,
            tokens: 4_800,
            pinned: false,
        });

        let warn_report = tracker.evaluate();
        assert!(warn_report.fits());
        assert!(warn_report.warning_triggered);
        assert_eq!(warn_report.utilization_percent, 85);

        tracker.push_segment(ContextSegment {
            id: "history".to_owned(),
            category: SegmentCategory::ConversationHistory,
            tokens: 2_000,
            pinned: false,
        });
        let overflow_report = tracker.evaluate();
        assert!(!overflow_report.fits());
        assert_eq!(overflow_report.overflow_tokens, 800);
        Ok(())
    }

    #[test]
    fn rejects_reserves_exceeding_window() {
        assert!(ContextWindowSpec::new(4096, 3500, 600, 85).is_err());
    }
}
