//! Interactive Artifact Viewer state for Markdown plans, Mermaid diagrams, and inline comments.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{GpuiShellError, Result};

/// Broad artifact category rendered inside the interactive viewer pane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArtifactKind {
    ImplementationPlan,
    Walkthrough,
    DiffSummary,
    QaReport,
}

/// Resolution lifecycle for an anchored inline review comment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CommentStatus {
    Open,
    Resolved,
}

/// Parsed structural block inside an artifact document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArtifactBlock {
    Heading { level: u8, text: String },
    Paragraph { text: String },
    CodeFence { language: String, code: String },
    Mermaid { diagram: String },
    ChecklistItem { id: String, text: String, checked: bool },
}

/// User or agent review comment anchored to a specific line range inside an artifact.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InlineComment {
    pub id: u64,
    pub author: String,
    pub start_line: usize,
    pub end_line: usize,
    pub body: String,
    pub status: CommentStatus,
}

/// Complete artifact document tracked by [`ArtifactViewerState`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactDocument {
    pub id: String,
    pub title: String,
    pub kind: ArtifactKind,
    pub revision: u32,
    pub blocks: Vec<ArtifactBlock>,
    pub comments: Vec<InlineComment>,
}

/// Aggregated badge counts displayed in the viewer header without querying raw block vectors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtifactSummary {
    pub total_blocks: usize,
    pub open_comments: usize,
    pub resolved_comments: usize,
    pub completed_checks: usize,
    pub total_checks: usize,
}

/// Stateful controller backing the GPU-rendered Artifact Viewer panel.
#[derive(Debug, Clone, Default)]
pub struct ArtifactViewerState {
    documents: BTreeMap<String, ArtifactDocument>,
    active_id: Option<String>,
    show_resolved_comments: bool,
    scroll_offset_px: f32,
    next_comment_id: u64,
}

impl ArtifactViewerState {
    /// Creates an empty Artifact Viewer state.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers or updates an artifact document and selects it when none is active.
    pub fn upsert_document(&mut self, doc: ArtifactDocument) {
        let id = doc.id.clone();
        self.documents.insert(id.clone(), doc);
        if self.active_id.is_none() {
            self.active_id = Some(id);
        }
    }

    /// Switches focus to `artifact_id` and resets scroll position.
    pub fn select(&mut self, artifact_id: &str) -> Result<&ArtifactDocument> {
        if !self.documents.contains_key(artifact_id) {
            return Err(GpuiShellError::NotFound(format!(
                "artifact '{artifact_id}' not found"
            )));
        }
        self.active_id = Some(artifact_id.to_owned());
        self.scroll_offset_px = 0.0;
        self.active_document()
    }

    /// Returns the currently active artifact document.
    pub fn active_document(&self) -> Result<&ArtifactDocument> {
        let id = self.active_id.as_deref().ok_or_else(|| {
            GpuiShellError::NotFound("no active artifact selected".to_owned())
        })?;
        self.documents.get(id).ok_or_else(|| {
            GpuiShellError::NotFound(format!("active artifact '{id}' missing from store"))
        })
    }

    /// Adds an anchored inline review comment to `artifact_id`.
    pub fn add_comment(
        &mut self,
        artifact_id: &str,
        author: impl Into<String>,
        start_line: usize,
        end_line: usize,
        body: impl Into<String>,
    ) -> Result<u64> {
        let body_text = body.into();
        if body_text.trim().is_empty() {
            return Err(GpuiShellError::InvalidState(
                "inline comment body cannot be empty".to_owned(),
            ));
        }
        if start_line == 0 || end_line < start_line {
            return Err(GpuiShellError::InvalidState(format!(
                "invalid comment line range {start_line}..={end_line}"
            )));
        }
        let doc = self.documents.get_mut(artifact_id).ok_or_else(|| {
            GpuiShellError::NotFound(format!("artifact '{artifact_id}' not found"))
        })?;

        self.next_comment_id = self.next_comment_id.saturating_add(1);
        let id = self.next_comment_id;
        doc.comments.push(InlineComment {
            id,
            author: author.into(),
            start_line,
            end_line,
            body: body_text,
            status: CommentStatus::Open,
        });
        debug!(target: "gpui_shell", artifact = artifact_id, comment_id = id, "added artifact comment");
        Ok(id)
    }

    /// Updates the status of an existing inline comment.
    pub fn set_comment_status(
        &mut self,
        artifact_id: &str,
        comment_id: u64,
        status: CommentStatus,
    ) -> Result<()> {
        let doc = self.documents.get_mut(artifact_id).ok_or_else(|| {
            GpuiShellError::NotFound(format!("artifact '{artifact_id}' not found"))
        })?;
        let comment = doc
            .comments
            .iter_mut()
            .find(|c| c.id == comment_id)
            .ok_or_else(|| {
                GpuiShellError::NotFound(format!("comment {comment_id} not found in '{artifact_id}'"))
            })?;
        comment.status = status;
        Ok(())
    }

    /// Toggles the checked state of a checklist item inside `artifact_id`.
    pub fn toggle_checklist_item(&mut self, artifact_id: &str, item_id: &str) -> Result<bool> {
        let doc = self.documents.get_mut(artifact_id).ok_or_else(|| {
            GpuiShellError::NotFound(format!("artifact '{artifact_id}' not found"))
        })?;
        for block in &mut doc.blocks {
            if let ArtifactBlock::ChecklistItem { id, checked, .. } = block {
                if id == item_id {
                    *checked = !*checked;
                    return Ok(*checked);
                }
            }
        }
        Err(GpuiShellError::NotFound(format!(
            "checklist item '{item_id}' not found in '{artifact_id}'"
        )))
    }

    /// Controls whether resolved comments remain visible in the side rail.
    pub fn set_show_resolved_comments(&mut self, show: bool) {
        self.show_resolved_comments = show;
    }

    /// Updates vertical scroll offset, clamping negative values to `0.0`.
    pub fn set_scroll_offset(&mut self, offset_px: f32) {
        self.scroll_offset_px = offset_px.max(0.0);
    }

    /// Returns visible comments for the active artifact honoring the resolved filter.
    pub fn visible_comments(&self) -> Result<Vec<&InlineComment>> {
        let doc = self.active_document()?;
        Ok(doc
            .comments
            .iter()
            .filter(|c| self.show_resolved_comments || c.status == CommentStatus::Open)
            .collect())
    }

    /// Computes summary metrics for `artifact_id`.
    pub fn summary(&self, artifact_id: &str) -> Result<ArtifactSummary> {
        let doc = self.documents.get(artifact_id).ok_or_else(|| {
            GpuiShellError::NotFound(format!("artifact '{artifact_id}' not found"))
        })?;

        let mut open_comments = 0usize;
        let mut resolved_comments = 0usize;
        for c in &doc.comments {
            match c.status {
                CommentStatus::Open => open_comments += 1,
                CommentStatus::Resolved => resolved_comments += 1,
            }
        }

        let mut completed_checks = 0usize;
        let mut total_checks = 0usize;
        for block in &doc.blocks {
            if let ArtifactBlock::ChecklistItem { checked, .. } = block {
                total_checks += 1;
                if *checked {
                    completed_checks += 1;
                }
            }
        }

        Ok(ArtifactSummary {
            total_blocks: doc.blocks.len(),
            open_comments,
            resolved_comments,
            completed_checks,
            total_checks,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manages_inline_comments_and_checklist_toggles() -> Result<()> {
        let mut state = ArtifactViewerState::new();
        state.upsert_document(ArtifactDocument {
            id: "plan-1".to_owned(),
            title: "Slice 9 Architecture Plan".to_owned(),
            kind: ArtifactKind::ImplementationPlan,
            revision: 1,
            blocks: vec![
                ArtifactBlock::Heading {
                    level: 1,
                    text: "Overview".to_owned(),
                },
                ArtifactBlock::Mermaid {
                    diagram: "graph LR; A-->B".to_owned(),
                },
                ArtifactBlock::ChecklistItem {
                    id: "c1".to_owned(),
                    text: "Implement undo stack".to_owned(),
                    checked: false,
                },
            ],
            comments: Vec::new(),
        });

        let comment_id = state.add_comment("plan-1", "reviewer", 2, 4, "Split lock scope")?;
        assert_eq!(state.visible_comments()?.len(), 1);
        state.set_comment_status("plan-1", comment_id, CommentStatus::Resolved)?;
        assert_eq!(state.visible_comments()?.len(), 0);
        state.set_show_resolved_comments(true);
        assert_eq!(state.visible_comments()?.len(), 1);

        assert!(state.toggle_checklist_item("plan-1", "c1")?);
        let summary = state.summary("plan-1")?;
        assert_eq!(summary.open_comments, 0);
        assert_eq!(summary.resolved_comments, 1);
        assert_eq!(summary.completed_checks, 1);
        assert_eq!(summary.total_checks, 1);
        Ok(())
    }
}
