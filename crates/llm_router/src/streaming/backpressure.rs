//! Module `llm_router::streaming::backpressure`.
//!
//! Domain responsibility: coalescing high-frequency token deltas under slow
//! UI/consumer backpressure while preserving event ordering across text, thoughts,
//! tool calls, and terminal completion markers.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{LlmRouterError, Result};
use crate::streaming::event_stream::StreamEvent;

/// Configuration bounds governing delta coalescing and bounded queue capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackpressurePolicy {
    pub max_queued_events: usize,
    pub coalesce_deltas_when_depth_above: usize,
    pub max_coalesced_delta_bytes: usize,
}

impl Default for BackpressurePolicy {
    fn default() -> Self {
        Self {
            max_queued_events: 512,
            coalesce_deltas_when_depth_above: 16,
            max_coalesced_delta_bytes: 8 * 1024,
        }
    }
}

/// Bounded streaming queue that merges adjacent text/thought deltas when saturated.
#[derive(Debug, Clone)]
pub struct StreamBackpressureQueue {
    policy: BackpressurePolicy,
    queue: VecDeque<StreamEvent>,
    coalesced_count: u64,
}

impl StreamBackpressureQueue {
    /// Creates a bounded backpressure queue after validating capacity invariants.
    pub fn new(policy: BackpressurePolicy) -> Result<Self> {
        if policy.max_queued_events == 0 || policy.max_coalesced_delta_bytes == 0 {
            return Err(LlmRouterError::InvalidState(
                "backpressure queue capacities must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            policy,
            queue: VecDeque::with_capacity(policy.max_queued_events.min(64)),
            coalesced_count: 0,
        })
    }

    /// Enqueues an incoming [`StreamEvent`], coalescing adjacent deltas when pressure rises.
    pub fn push(&mut self, event: StreamEvent) -> Result<()> {
        let under_pressure = self.queue.len() >= self.policy.coalesce_deltas_when_depth_above;
        if under_pressure || self.queue.len() >= self.policy.max_queued_events {
            if self.try_coalesce_back(&event) {
                self.coalesced_count = self.coalesced_count.saturating_add(1);
                return Ok(());
            }
        }

        if self.queue.len() >= self.policy.max_queued_events {
            return Err(LlmRouterError::StreamClosed(format!(
                "stream backpressure queue full ({} events)",
                self.policy.max_queued_events
            )));
        }
        self.queue.push_back(event);
        Ok(())
    }

    /// Pops the next event ready for UI consumption.
    pub fn pop(&mut self) -> Option<StreamEvent> {
        self.queue.pop_front()
    }

    /// Number of currently buffered events.
    #[must_use]
    pub fn len(&self) -> usize {
        self.queue.len()
    }

    /// Returns `true` when no events remain queued.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }

    /// Cumulative number of delta events absorbed by backpressure coalescing.
    #[must_use]
    pub const fn coalesced_count(&self) -> u64 {
        self.coalesced_count
    }

    fn try_coalesce_back(&mut self, incoming: &StreamEvent) -> bool {
        let Some(back) = self.queue.back_mut() else {
            return false;
        };
        match (back, incoming) {
            (StreamEvent::TextDelta(acc), StreamEvent::TextDelta(next)) => {
                if acc.len().saturating_add(next.len()) <= self.policy.max_coalesced_delta_bytes {
                    acc.push_str(next);
                    true
                } else {
                    false
                }
            }
            (StreamEvent::ThoughtDelta(acc), StreamEvent::ThoughtDelta(next)) => {
                if acc.len().saturating_add(next.len()) <= self.policy.max_coalesced_delta_bytes {
                    acc.push_str(next);
                    true
                } else {
                    false
                }
            }
            _ => {
                debug!(
                    target: "llm_router",
                    queued = self.queue.len(),
                    "non-mergeable stream event enqueued under backpressure"
                );
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coalesces_adjacent_text_deltas_under_queue_pressure() -> Result<()> {
        let mut q = StreamBackpressureQueue::new(BackpressurePolicy {
            max_queued_events: 4,
            coalesce_deltas_when_depth_above: 1,
            max_coalesced_delta_bytes: 1024,
        })?;

        q.push(StreamEvent::TextDelta("Hello".to_owned()))?;
        q.push(StreamEvent::TextDelta(" ".to_owned()))?;
        q.push(StreamEvent::TextDelta("world!".to_owned()))?;
        assert_eq!(q.len(), 1);
        assert_eq!(q.coalesced_count(), 2);
        assert_eq!(q.pop(), Some(StreamEvent::TextDelta("Hello world!".to_owned())));
        Ok(())
    }
}
