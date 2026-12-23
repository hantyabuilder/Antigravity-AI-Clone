//! Threaded inline review comments anchored to artifact line ranges with edit shifting.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{GpuiShellError, Result};

/// Stable handle identifying a threaded inline review conversation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ThreadId(pub u64);

/// Inclusive 1-based line range anchoring a thread inside an artifact document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentAnchor {
    pub artifact_id: String,
    pub start_line: usize,
    pub end_line: usize,
}

impl CommentAnchor {
    /// Returns `true` when `line` falls inside this thread's anchored range.
    #[must_use]
    pub fn covers_line(&self, line: usize) -> bool {
        line >= self.start_line && line <= self.end_line
    }
}

/// Individual message posted inside a [`CommentThread`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentMessage {
    pub id: u64,
    pub author: String,
    pub body: String,
    pub created_at_s: u64,
}

/// Threaded conversation bound to an artifact range with resolution tracking.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentThread {
    pub id: ThreadId,
    pub anchor: CommentAnchor,
    pub resolved: bool,
    pub messages: Vec<CommentMessage>,
}

/// Store managing anchored inline review threads across all open artifacts.
#[derive(Debug, Clone, Default)]
pub struct CommentsEngine {
    threads: BTreeMap<ThreadId, CommentThread>,
    next_thread_id: u64,
    next_message_id: u64,
}

impl CommentsEngine {
    /// Creates an empty review comment store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens a new anchored review thread containing an initial message.
    pub fn open_thread(
        &mut self,
        artifact_id: impl Into<String>,
        start_line: usize,
        end_line: usize,
        author: impl Into<String>,
        body: impl Into<String>,
        created_at_s: u64,
    ) -> Result<ThreadId> {
        if start_line == 0 || end_line < start_line {
            return Err(GpuiShellError::InvalidState(format!(
                "invalid comment anchor range {start_line}..={end_line}"
            )));
        }
        let body_text = body.into();
        if body_text.trim().is_empty() {
            return Err(GpuiShellError::InvalidState(
                "comment body cannot be empty".to_owned(),
            ));
        }

        self.next_thread_id = self.next_thread_id.saturating_add(1);
        self.next_message_id = self.next_message_id.saturating_add(1);
        let thread_id = ThreadId(self.next_thread_id);
        let message = CommentMessage {
            id: self.next_message_id,
            author: author.into(),
            body: body_text,
            created_at_s,
        };
        let artifact = artifact_id.into();
        debug!(
            target: "gpui_shell",
            thread = thread_id.0,
            artifact = %artifact,
            start_line,
            end_line,
            "opened inline comment thread"
        );
        self.threads.insert(
            thread_id,
            CommentThread {
                id: thread_id,
                anchor: CommentAnchor {
                    artifact_id: artifact,
                    start_line,
                    end_line,
                },
                resolved: false,
                messages: vec![message],
            },
        );
        Ok(thread_id)
    }

    /// Appends a reply message to an existing thread.
    pub fn reply(
        &mut self,
        thread_id: ThreadId,
        author: impl Into<String>,
        body: impl Into<String>,
        created_at_s: u64,
    ) -> Result<u64> {
        let body_text = body.into();
        if body_text.trim().is_empty() {
            return Err(GpuiShellError::InvalidState(
                "reply body cannot be empty".to_owned(),
            ));
        }
        let thread = self.threads.get_mut(&thread_id).ok_or_else(|| {
            GpuiShellError::NotFound(format!("comment thread {} not found", thread_id.0))
        })?;
        self.next_message_id = self.next_message_id.saturating_add(1);
        let msg_id = self.next_message_id;
        thread.messages.push(CommentMessage {
            id: msg_id,
            author: author.into(),
            body: body_text,
            created_at_s,
        });
        Ok(msg_id)
    }

    /// Sets the resolved flag on a thread.
    pub fn set_resolved(&mut self, thread_id: ThreadId, resolved: bool) -> Result<()> {
        let thread = self.threads.get_mut(&thread_id).ok_or_else(|| {
            GpuiShellError::NotFound(format!("comment thread {} not found", thread_id.0))
        })?;
        thread.resolved = resolved;
        Ok(())
    }

    /// Adjusts line anchors inside `artifact_id` after inserting (`>0`) or deleting (`<0`) lines at `at_line`.
    pub fn shift_anchors(&mut self, artifact_id: &str, at_line: usize, line_delta: isize) {
        for thread in self.threads.values_mut() {
            if thread.anchor.artifact_id != artifact_id {
                continue;
            }
            if thread.anchor.start_line >= at_line {
                thread.anchor.start_line = apply_line_delta(thread.anchor.start_line, line_delta);
            }
            if thread.anchor.end_line >= at_line {
                thread.anchor.end_line = apply_line_delta(thread.anchor.end_line, line_delta)
                    .max(thread.anchor.start_line);
            }
        }
    }

    /// Lists threads anchored inside `artifact_id`, optionally excluding resolved conversations.
    #[must_use]
    pub fn threads_for_artifact(
        &self,
        artifact_id: &str,
        include_resolved: bool,
    ) -> Vec<&CommentThread> {
        self.threads
            .values()
            .filter(|t| t.anchor.artifact_id == artifact_id)
            .filter(|t| include_resolved || !t.resolved)
            .collect()
    }
}

fn apply_line_delta(line: usize, delta: isize) -> usize {
    if delta >= 0 {
        line.saturating_add(delta.unsigned_abs()).max(1)
    } else {
        line.saturating_sub(delta.unsigned_abs()).max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manages_threads_replies_resolution_and_anchor_shifts() -> Result<()> {
        let mut store = CommentsEngine::new();
        let tid = store.open_thread("plan-1", 5, 7, "user", "Clarify lock order", 10)?;
        store.reply(tid, "agent", "Updated section with mutex order.", 20)?;
        store.shift_anchors("plan-1", 3, 2);

        let open = store.threads_for_artifact("plan-1", false);
        assert_eq!(open.len(), 1);
        assert_eq!(open[0].anchor.start_line, 7);
        assert_eq!(open[0].anchor.end_line, 9);
        assert_eq!(open[0].messages.len(), 2);

        store.set_resolved(tid, true)?;
        assert!(store.threads_for_artifact("plan-1", false).is_empty());
        assert_eq!(store.threads_for_artifact("plan-1", true).len(), 1);
        Ok(())
    }
}
