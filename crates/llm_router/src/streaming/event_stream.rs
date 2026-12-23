//! Unified streaming event channel and delta aggregator across model providers.

use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use crate::budget::token_budget::TokenUsage;
use crate::error::Result;

/// Sender handle pushing normalized events to consumers.
pub type EventStreamSender = mpsc::Sender<Result<StreamEvent>>;

/// Receiver handle consuming normalized streaming events.
pub type EventStreamReceiver = mpsc::Receiver<Result<StreamEvent>>;

/// Normalized token/tool event emitted by local or cloud streaming decoders.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum StreamEvent {
    /// Incremental assistant text chunk.
    TextDelta(String),
    /// Incremental reasoning/thought trace chunk.
    ThoughtDelta(String),
    /// Incremental JSON argument payload for a named tool call.
    ToolCallDelta {
        call_id: String,
        tool_name: String,
        arguments_fragment: String,
    },
    /// Terminal event indicating generation finished cleanly.
    Completed {
        usage: TokenUsage,
        stop_reason: String,
    },
}

/// Aggregated output accumulated after draining an [`EventStreamReceiver`].
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct StreamSummary {
    pub text: String,
    pub thoughts: String,
    pub usage: TokenUsage,
    pub stop_reason: String,
    pub event_count: usize,
}

/// Creates a bounded streaming channel enforcing explicit backpressure.
#[must_use]
pub fn create_event_stream(buffer: usize) -> (EventStreamSender, EventStreamReceiver) {
    mpsc::channel(buffer.max(1))
}

/// Consumes all events from `receiver` until closed or an error occurs.
pub async fn collect_stream(mut receiver: EventStreamReceiver) -> Result<StreamSummary> {
    let mut summary = StreamSummary::default();

    while let Some(item) = receiver.recv().await {
        let event = item?;
        summary.event_count = summary.event_count.saturating_add(1);
        match event {
            StreamEvent::TextDelta(delta) => summary.text.push_str(&delta),
            StreamEvent::ThoughtDelta(delta) => summary.thoughts.push_str(&delta),
            StreamEvent::ToolCallDelta { .. } => {}
            StreamEvent::Completed { usage, stop_reason } => {
                summary.usage = usage;
                summary.stop_reason = stop_reason;
            }
        }
    }

    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn collects_text_and_completion_usage() -> Result<()> {
        let (tx, rx) = create_event_stream(8);
        tx.send(Ok(StreamEvent::TextDelta("Hello ".to_owned()))).await.ok();
        tx.send(Ok(StreamEvent::TextDelta("world".to_owned()))).await.ok();
        tx.send(Ok(StreamEvent::Completed {
            usage: TokenUsage {
                prompt_tokens: 12,
                completion_tokens: 2,
                cached_tokens: 8,
            },
            stop_reason: "stop".to_owned(),
        }))
        .await
        .ok();
        drop(tx);

        let summary = collect_stream(rx).await?;
        assert_eq!(summary.text, "Hello world");
        assert_eq!(summary.usage.completion_tokens, 2);
        assert_eq!(summary.stop_reason, "stop");
        assert_eq!(summary.event_count, 3);
        Ok(())
    }
}
