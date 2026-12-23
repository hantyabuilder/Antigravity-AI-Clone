//! Module `gpui_shell::artifact_viewer::artifact_viewer_types`.
//!
//! Domain responsibility: view modes, review approval decisions, anchored
//! inline comment drafts, filter options, and GPU frame budgets for the
//! interactive Artifact Viewer panel.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};

use super::artifact_viewer_state::ArtifactKind;

/// Layout mode controlling how the Artifact Viewer presents plan/walkthrough panes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactViewMode {
    #[default]
    RenderedMarkdown,
    RawSource,
    SplitWithComments,
}

/// Review verdict submitted by the user on an active artifact (e.g. Implementation Plan).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewDecision {
    Approved,
    ChangesRequested,
    CommentOnly,
}

/// 1-based line span pinning an inline comment to an artifact section.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnchorSpan {
    pub start_line: usize,
    pub end_line: usize,
    pub text_quote: Option<String>,
}

impl AnchorSpan {
    /// Validates 1-based non-inverted anchor line numbers.
    pub fn validate(&self) -> Result<()> {
        if self.start_line == 0 || self.end_line == 0 {
            return Err(GpuiShellError::InvalidState(
                "artifact comment anchor lines are 1-based and must be >= 1".to_owned(),
            ));
        }
        if self.end_line < self.start_line {
            return Err(GpuiShellError::InvalidState(
                "artifact comment anchor end_line cannot precede start_line".to_owned(),
            ));
        }
        Ok(())
    }

    /// Number of lines highlighted by this comment anchor.
    #[must_use]
    pub const fn line_count(&self) -> usize {
        self.end_line.saturating_sub(self.start_line).saturating_add(1)
    }
}

/// Validated draft payload created before committing an inline review comment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommentDraft {
    pub artifact_id: String,
    pub anchor: AnchorSpan,
    pub body: String,
}

impl CommentDraft {
    /// Validates non-empty artifact ID, anchor bounds, and non-blank comment text.
    pub fn validate(&self) -> Result<()> {
        if self.artifact_id.trim().is_empty() {
            return Err(GpuiShellError::InvalidState(
                "comment draft artifact_id cannot be empty".to_owned(),
            ));
        }
        self.anchor.validate()?;
        if self.body.trim().is_empty() {
            return Err(GpuiShellError::InvalidState(
                "comment draft body cannot be empty".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Sidebar/toolbar filter options applied to artifact blocks and comments.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ArtifactFilterOptions {
    pub kinds: Vec<ArtifactKind>,
    pub show_resolved_comments: bool,
    pub only_uncompleted_checklists: bool,
    pub search_query: String,
}

/// GPU tessellation and typography limits for smooth 120 FPS artifact scrolling.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ArtifactRenderBudget {
    pub max_blocks_per_frame: usize,
    pub max_mermaid_nodes: usize,
    pub code_font_size_px: f32,
}

impl Default for ArtifactRenderBudget {
    fn default() -> Self {
        Self {
            max_blocks_per_frame: 256,
            max_mermaid_nodes: 120,
            code_font_size_px: 13.0,
        }
    }
}

impl ArtifactRenderBudget {
    /// Validates positive block/node limits and readable finite font sizes.
    pub fn validate(&self) -> Result<()> {
        if self.max_blocks_per_frame == 0 || self.max_mermaid_nodes == 0 {
            return Err(GpuiShellError::InvalidState(
                "artifact render block and mermaid node limits must be > 0".to_owned(),
            ));
        }
        if !self.code_font_size_px.is_finite()
            || self.code_font_size_px < 8.0
            || self.code_font_size_px > 48.0
        {
            return Err(GpuiShellError::InvalidState(
                "code_font_size_px must be within [8.0, 48.0]".to_owned(),
            ));
        }
        Ok(())
    }
}

/// High-level user action emitted by the Artifact Viewer back to Mission Control.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactReviewAction {
    SubmitDecision {
        artifact_id: String,
        decision: ReviewDecision,
        open_comment_count: usize,
    },
    ToggleChecklistItem {
        artifact_id: String,
        item_id: String,
        checked: bool,
    },
    JumpToSource {
        file_path: String,
        line: usize,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_anchor_spans_comment_drafts_and_render_budget() -> Result<()> {
        let draft = CommentDraft {
            artifact_id: "plan-01".to_owned(),
            anchor: AnchorSpan {
                start_line: 12,
                end_line: 15,
                text_quote: Some("Use MSRV 1.85".to_owned()),
            },
            body: "Keep nested if-let blocks here.".to_owned(),
        };
        draft.validate()?;
        assert_eq!(draft.anchor.line_count(), 4);

        let blank_draft = CommentDraft {
            body: "   ".to_owned(),
            ..draft
        };
        assert!(blank_draft.validate().is_err());

        ArtifactRenderBudget::default().validate()?;
        let bad_font = ArtifactRenderBudget {
            code_font_size_px: 4.0,
            ..ArtifactRenderBudget::default()
        };
        assert!(bad_font.validate().is_err());
        Ok(())
    }
}
