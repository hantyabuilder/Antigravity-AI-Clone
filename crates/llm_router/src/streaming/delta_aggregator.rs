//! Module `llm_router::streaming::delta_aggregator`.
//!
//! Domain responsibility: assembles streamed text, reasoning, finish reason,
//! and token usage chunks into a complete turn while computing TTFT and
//! throughput metrics.

use crate::error::{LlmRouterError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Cumulative token accounting emitted by an LLM provider stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct StreamUsage {
    pub prompt_tokens: u64,
    pub completion_tokens: u64,
    pub cached_prompt_tokens: u64,
}

impl StreamUsage {
    /// Total tokens billed/consumed across prompt and completion.
    #[must_use]
    pub fn total_tokens(self) -> u64 {
        self.prompt_tokens.saturating_add(self.completion_tokens)
    }
}

/// Terminal reason reported when a stream concludes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FinishReason {
    Stop,
    Length,
    ToolCalls,
    ContentFilter,
    Other(String),
}

/// Single normalized delta pushed into [`DeltaAggregator`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum StreamDelta {
    Text { content: String, timestamp_ms: u64 },
    Reasoning { content: String, timestamp_ms: u64 },
    Usage(StreamUsage),
    Finish { reason: FinishReason, timestamp_ms: u64 },
}

/// Finalized assistant turn produced when streaming ends.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AggregatedTurn {
    pub text: String,
    pub reasoning: String,
    pub finish_reason: Option<FinishReason>,
    pub usage: StreamUsage,
    pub chunk_count: u64,
    pub ttft_ms: Option<u64>,
    pub total_duration_ms: u64,
    pub tokens_per_second: f64,
}

/// Accumulates streamed chunks for a single completion request.
#[derive(Debug, Clone)]
pub struct DeltaAggregator {
    started_at_ms: u64,
    first_token_at_ms: Option<u64>,
    last_event_at_ms: u64,
    max_output_bytes: usize,
    text: String,
    reasoning: String,
    finish_reason: Option<FinishReason>,
    usage: StreamUsage,
    chunk_count: u64,
    closed: bool,
}

impl DeltaAggregator {
    /// Creates a new aggregator with a start timestamp and maximum output cap.
    pub fn new(started_at_ms: u64, max_output_bytes: usize) -> Result<Self> {
        if max_output_bytes == 0 {
            return Err(LlmRouterError::InvalidState(
                "max_output_bytes must be greater than zero".to_owned(),
            ));
        }
        debug!(target: "llm_router", max_output_bytes, "initialized DeltaAggregator");
        Ok(Self {
            started_at_ms,
            first_token_at_ms: None,
            last_event_at_ms: started_at_ms,
            max_output_bytes,
            text: String::new(),
            reasoning: String::new(),
            finish_reason: None,
            usage: StreamUsage::default(),
            chunk_count: 0,
            closed: false,
        })
    }

    /// Ingests a single streamed delta chunk.
    pub fn push(&mut self, delta: StreamDelta) -> Result<()> {
        if self.closed {
            return Err(LlmRouterError::StreamClosed(
                "received delta after stream finished".to_owned(),
            ));
        }
        match delta {
            StreamDelta::Text {
                content,
                timestamp_ms,
            } => {
                if self.text.len().saturating_add(content.len()) > self.max_output_bytes {
                    return Err(LlmRouterError::Protocol(
                        "streamed text exceeded max_output_bytes".to_owned(),
                    ));
                }
                if !content.is_empty() && self.first_token_at_ms.is_none() {
                    self.first_token_at_ms = Some(timestamp_ms);
                }
                self.last_event_at_ms = self.last_event_at_ms.max(timestamp_ms);
                self.text.push_str(&content);
                self.chunk_count = self.chunk_count.saturating_add(1);
            }
            StreamDelta::Reasoning {
                content,
                timestamp_ms,
            } => {
                if self.reasoning.len().saturating_add(content.len()) > self.max_output_bytes {
                    return Err(LlmRouterError::Protocol(
                        "streamed reasoning exceeded max_output_bytes".to_owned(),
                    ));
                }
                if !content.is_empty() && self.first_token_at_ms.is_none() {
                    self.first_token_at_ms = Some(timestamp_ms);
                }
                self.last_event_at_ms = self.last_event_at_ms.max(timestamp_ms);
                self.reasoning.push_str(&content);
                self.chunk_count = self.chunk_count.saturating_add(1);
            }
            StreamDelta::Usage(usage) => {
                self.usage = usage;
            }
            StreamDelta::Finish {
                reason,
                timestamp_ms,
            } => {
                self.last_event_at_ms = self.last_event_at_ms.max(timestamp_ms);
                self.finish_reason = Some(reason);
                self.closed = true;
            }
        }
        Ok(())
    }

    /// Consumes the aggregator and returns the finalized [`AggregatedTurn`].
    #[must_use]
    pub fn finish(self) -> AggregatedTurn {
        let total_duration_ms = self.last_event_at_ms.saturating_sub(self.started_at_ms);
        let ttft_ms = self
            .first_token_at_ms
            .map(|t| t.saturating_sub(self.started_at_ms));
        let tokens_per_second = if total_duration_ms > 0 && self.usage.completion_tokens > 0 {
            (self.usage.completion_tokens as f64) / ((total_duration_ms as f64) / 1000.0)
        } else {
            0.0
        };
        AggregatedTurn {
            text: self.text,
            reasoning: self.reasoning,
            finish_reason: self.finish_reason,
            usage: self.usage,
            chunk_count: self.chunk_count,
            ttft_ms,
            total_duration_ms,
            tokens_per_second,
        }
    }

    /// Returns true once a `Finish` delta has been received.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.closed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aggregates_text_reasoning_usage_and_metrics() -> Result<()> {
        let mut agg = DeltaAggregator::new(1000, 4096)?;
        agg.push(StreamDelta::Reasoning {
            content: "thinking".to_owned(),
            timestamp_ms: 1120,
        })?;
        agg.push(StreamDelta::Text {
            content: "hello ".to_owned(),
            timestamp_ms: 1200,
        })?;
        agg.push(StreamDelta::Text {
            content: "world".to_owned(),
            timestamp_ms: 1500,
        })?;
        agg.push(StreamDelta::Usage(StreamUsage {
            prompt_tokens: 100,
            completion_tokens: 50,
            cached_prompt_tokens: 40,
        }))?;
        agg.push(StreamDelta::Finish {
            reason: FinishReason::Stop,
            timestamp_ms: 2000,
        })?;

        assert!(agg.push(StreamDelta::Text {
            content: "late".to_owned(),
            timestamp_ms: 2100,
        }).is_err());

        let turn = agg.finish();
        assert_eq!(turn.text, "hello world");
        assert_eq!(turn.reasoning, "thinking");
        assert_eq!(turn.ttft_ms, Some(120));
        assert_eq!(turn.total_duration_ms, 1000);
        assert_eq!(turn.tokens_per_second, 50.0);
        assert_eq!(turn.usage.total_tokens(), 150);
        Ok(())
    }
}
