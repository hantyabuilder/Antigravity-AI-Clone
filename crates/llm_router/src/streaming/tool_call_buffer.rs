//! Module `llm_router::streaming::tool_call_buffer`.
//!
//! Domain responsibility: buffers partial JSON argument fragments for multiple
//! concurrent streamed tool calls, validates size bounds, and parses each slot
//! independently upon stream completion.

use crate::error::{LlmRouterError, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use tracing::debug;

/// Completed and JSON-validated tool call ready for agent execution.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompletedToolCall {
    pub index: usize,
    pub call_id: String,
    pub name: String,
    pub arguments: Value,
}

/// Error emitted for a single malformed tool-call slot without discarding siblings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolCallParseError {
    pub index: usize,
    pub call_id: String,
    pub name: String,
    pub raw_arguments: String,
    pub reason: String,
}

/// Result of finalizing all buffered tool-call slots.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FinalizedToolCalls {
    pub calls: Vec<CompletedToolCall>,
    pub errors: Vec<ToolCallParseError>,
}

#[derive(Debug, Clone, Default)]
struct PartialSlot {
    call_id: String,
    name: String,
    args_buf: String,
}

/// Accumulates streamed parallel tool-call argument fragments keyed by slot index.
#[derive(Debug, Clone)]
pub struct ToolCallBuffer {
    slots: BTreeMap<usize, PartialSlot>,
    max_slots: usize,
    max_args_bytes_per_slot: usize,
}

impl ToolCallBuffer {
    /// Constructs a bounded buffer for streamed tool calls.
    pub fn new(max_slots: usize, max_args_bytes_per_slot: usize) -> Result<Self> {
        if max_slots == 0 || max_args_bytes_per_slot == 0 {
            return Err(LlmRouterError::InvalidState(
                "tool call buffer limits must be greater than zero".to_owned(),
            ));
        }
        debug!(
            target: "llm_router",
            max_slots,
            max_args_bytes_per_slot,
            "initialized ToolCallBuffer"
        );
        Ok(Self {
            slots: BTreeMap::new(),
            max_slots,
            max_args_bytes_per_slot,
        })
    }

    /// Appends metadata or a partial JSON argument fragment to tool slot `index`.
    pub fn push_fragment(
        &mut self,
        index: usize,
        call_id: Option<&str>,
        name: Option<&str>,
        arguments_delta: &str,
    ) -> Result<()> {
        if !self.slots.contains_key(&index) && self.slots.len() >= self.max_slots {
            return Err(LlmRouterError::Protocol(format!(
                "streamed tool call slots exceeded limit ({})",
                self.max_slots
            )));
        }
        let slot = self.slots.entry(index).or_default();
        if let Some(id) = call_id {
            if !id.is_empty() {
                slot.call_id = id.to_owned();
            }
        }
        if let Some(fn_name) = name {
            if !fn_name.is_empty() {
                slot.name.push_str(fn_name);
            }
        }
        if slot.args_buf.len().saturating_add(arguments_delta.len()) > self.max_args_bytes_per_slot {
            return Err(LlmRouterError::Protocol(format!(
                "tool call slot {index} arguments exceeded {} bytes",
                self.max_args_bytes_per_slot
            )));
        }
        slot.args_buf.push_str(arguments_delta);
        Ok(())
    }

    /// Returns the number of active tool-call slots buffered.
    #[must_use]
    pub fn slot_count(&self) -> usize {
        self.slots.len()
    }

    /// Consumes all buffered slots, parsing each JSON argument object independently.
    #[must_use]
    pub fn finalize(self) -> FinalizedToolCalls {
        let mut calls = Vec::new();
        let mut errors = Vec::new();

        for (index, slot) in self.slots {
            let trimmed_name = slot.name.trim().to_owned();
            if trimmed_name.is_empty() {
                errors.push(ToolCallParseError {
                    index,
                    call_id: slot.call_id,
                    name: String::new(),
                    raw_arguments: slot.args_buf,
                    reason: "missing tool function name".to_owned(),
                });
                continue;
            }
            let raw = if slot.args_buf.trim().is_empty() {
                "{}"
            } else {
                slot.args_buf.trim()
            };
            match serde_json::from_str::<Value>(raw) {
                Ok(arguments) => calls.push(CompletedToolCall {
                    index,
                    call_id: if slot.call_id.is_empty() {
                        format!("call_{index}")
                    } else {
                        slot.call_id
                    },
                    name: trimmed_name,
                    arguments,
                }),
                Err(err) => errors.push(ToolCallParseError {
                    index,
                    call_id: slot.call_id,
                    name: trimmed_name,
                    raw_arguments: slot.args_buf,
                    reason: err.to_string(),
                }),
            }
        }

        FinalizedToolCalls { calls, errors }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reassembles_parallel_calls_and_isolates_bad_json() -> Result<()> {
        let mut buf = ToolCallBuffer::new(8, 1024)?;
        buf.push_fragment(0, Some("c0"), Some("read_file"), r#"{"path":"#)?;
        buf.push_fragment(1, Some("c1"), Some("bad_tool"), r#"{"unterminated"#)?;
        buf.push_fragment(0, None, None, r#""src/lib.rs"}"#)?;

        let out = buf.finalize();
        assert_eq!(out.calls.len(), 1);
        assert_eq!(out.calls[0].name, "read_file");
        assert_eq!(out.calls[0].arguments["path"], "src/lib.rs");
        assert_eq!(out.errors.len(), 1);
        assert_eq!(out.errors[0].name, "bad_tool");
        Ok(())
    }
}
