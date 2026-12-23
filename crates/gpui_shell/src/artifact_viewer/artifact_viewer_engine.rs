//! Module `gpui_shell::artifact_viewer::artifact_viewer_engine`.
//!
//! Domain responsibility: interactive controller uniting [`ArtifactViewerState`],
//! view mode switching, filtered block/comment queries, validated draft comment
//! submission, and review decision emission for plans and walkthroughs.

use tracing::debug;

use crate::error::{GpuiShellError, Result};

use super::artifact_viewer_state::{
    ArtifactBlock, ArtifactDocument, ArtifactSummary, ArtifactViewerState, CommentStatus,
    InlineComment,
};
use super::artifact_viewer_types::{
    ArtifactFilterOptions, ArtifactRenderBudget, ArtifactReviewAction, ArtifactViewMode,
    CommentDraft, ReviewDecision,
};

/// Renderable slice of an artifact ready for GPUI pane layout passes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArtifactRenderSlice<'a> {
    pub artifact_id: &'a str,
    pub title: &'a str,
    pub view_mode: ArtifactViewMode,
    pub visible_blocks: Vec<&'a ArtifactBlock>,
    pub visible_comments: Vec<&'a InlineComment>,
    pub summary: ArtifactSummary,
    pub truncated_by_budget: bool,
}

/// Interactive engine wrapping [`ArtifactViewerState`] with review workflows and render budgets.
#[derive(Debug, Clone)]
pub struct ArtifactViewerEngine {
    state: ArtifactViewerState,
    view_mode: ArtifactViewMode,
    render_budget: ArtifactRenderBudget,
    decisions: Vec<ArtifactReviewAction>,
}

impl ArtifactViewerEngine {
    /// Constructs a new [`ArtifactViewerEngine`] after validating its GPU render budget.
    pub fn new(render_budget: ArtifactRenderBudget) -> Result<Self> {
        render_budget.validate()?;
        Ok(Self {
            state: ArtifactViewerState::new(),
            view_mode: ArtifactViewMode::default(),
            render_budget,
            decisions: Vec::new(),
        })
    }

    /// Borrows the underlying artifact state store.
    #[must_use]
    pub const fn state(&self) -> &ArtifactViewerState {
        &self.state
    }

    /// Returns the active presentation mode.
    #[must_use]
    pub const fn view_mode(&self) -> ArtifactViewMode {
        self.view_mode
    }

    /// Switches presentation mode (rendered Markdown, raw source, or split comments).
    pub fn set_view_mode(&mut self, mode: ArtifactViewMode) {
        self.view_mode = mode;
    }

    /// Registers or replaces an artifact document.
    pub fn upsert_document(&mut self, doc: ArtifactDocument) {
        self.state.upsert_document(doc);
    }

    /// Selects the active artifact by ID.
    pub fn select_artifact(&mut self, artifact_id: &str) -> Result<&ArtifactDocument> {
        self.state.select(artifact_id)
    }

    /// Adjusts scroll offset on the active pane.
    pub fn scroll_to(&mut self, offset_px: f32) {
        self.state.set_scroll_offset(offset_px);
    }

    /// Validates a [`CommentDraft`] and persists it as an anchored inline review comment.
    pub fn submit_comment_draft(
        &mut self,
        author: impl Into<String>,
        draft: CommentDraft,
    ) -> Result<u64> {
        draft.validate()?;
        self.state.add_comment(
            &draft.artifact_id,
            author,
            draft.anchor.start_line,
            draft.anchor.end_line,
            draft.body,
        )
    }

    /// Resolves or re-opens an existing inline comment.
    pub fn set_comment_status(
        &mut self,
        artifact_id: &str,
        comment_id: u64,
        status: CommentStatus,
    ) -> Result<()> {
        self.state.set_comment_status(artifact_id, comment_id, status)
    }

    /// Toggles a checklist item and records an [`ArtifactReviewAction`] audit entry.
    pub fn toggle_checklist(&mut self, artifact_id: &str, item_id: &str) -> Result<bool> {
        let checked = self.state.toggle_checklist_item(artifact_id, item_id)?;
        self.decisions.push(ArtifactReviewAction::ToggleChecklistItem {
            artifact_id: artifact_id.to_owned(),
            item_id: item_id.to_owned(),
            checked,
        });
        Ok(checked)
    }

    /// Records an approval or change-request verdict for `artifact_id`.
    pub fn submit_review_decision(
        &mut self,
        artifact_id: &str,
        decision: ReviewDecision,
    ) -> Result<ArtifactReviewAction> {
        let summary = self.state.summary(artifact_id)?;
        if decision == ReviewDecision::Approved && summary.open_comments > 0 {
            return Err(GpuiShellError::InvalidState(format!(
                "cannot approve '{artifact_id}' while {} open comment(s) remain",
                summary.open_comments
            )));
        }
        let action = ArtifactReviewAction::SubmitDecision {
            artifact_id: artifact_id.to_owned(),
            decision,
            open_comment_count: summary.open_comments,
        };
        self.decisions.push(action.clone());
        debug!(
            target: "gpui_shell",
            artifact = artifact_id,
            ?decision,
            "submitted artifact review decision"
        );
        Ok(action)
    }

    /// Returns all recorded review actions in chronological order.
    #[must_use]
    pub fn review_history(&self) -> &[ArtifactReviewAction] {
        &self.decisions
    }

    /// Produces a filtered, frame-budget-bounded slice for rendering the active artifact.
    pub fn build_render_slice(&self, filter: &ArtifactFilterOptions) -> Result<ArtifactRenderSlice<'_>> {
        let doc = self.state.active_document()?;
        if !filter.kinds.is_empty() && !filter.kinds.contains(&doc.kind) {
            return Err(GpuiShellError::InvalidState(format!(
                "active artifact '{}' does not match requested kind filter",
                doc.id
            )));
        }
        let query = filter.search_query.trim().to_ascii_lowercase();
        let mut matched_blocks: Vec<&ArtifactBlock> = Vec::new();
        for block in &doc.blocks {
            if filter.only_uncompleted_checklists {
                if let ArtifactBlock::ChecklistItem { checked: true, .. } = block {
                    continue;
                }
            }
            if !query.is_empty() && !block_matches_query(block, &query) {
                continue;
            }
            matched_blocks.push(block);
        }

        let truncated_by_budget = matched_blocks.len() > self.render_budget.max_blocks_per_frame;
        matched_blocks.truncate(self.render_budget.max_blocks_per_frame);

        let visible_comments: Vec<&InlineComment> = doc
            .comments
            .iter()
            .filter(|c| filter.show_resolved_comments || c.status == CommentStatus::Open)
            .collect();

        let summary = self.state.summary(&doc.id)?;
        Ok(ArtifactRenderSlice {
            artifact_id: &doc.id,
            title: &doc.title,
            view_mode: self.view_mode,
            visible_blocks: matched_blocks,
            visible_comments,
            summary,
            truncated_by_budget,
        })
    }
}

fn block_matches_query(block: &ArtifactBlock, query_lower: &str) -> bool {
    match block {
        ArtifactBlock::Heading { text, .. } | ArtifactBlock::Paragraph { text } => {
            text.to_ascii_lowercase().contains(query_lower)
        }
        ArtifactBlock::CodeFence { language, code } => {
            language.to_ascii_lowercase().contains(query_lower)
                || code.to_ascii_lowercase().contains(query_lower)
        }
        ArtifactBlock::Mermaid { diagram } => diagram.to_ascii_lowercase().contains(query_lower),
        ArtifactBlock::ChecklistItem { text, .. } => text.to_ascii_lowercase().contains(query_lower),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::artifact_viewer::artifact_viewer_state::ArtifactKind;
    use crate::artifact_viewer::artifact_viewer_types::AnchorSpan;

    #[test]
    fn enforces_open_comment_gate_and_builds_render_slice() -> Result<()> {
        let mut engine = ArtifactViewerEngine::new(ArtifactRenderBudget {
            max_blocks_per_frame: 2,
            ..ArtifactRenderBudget::default()
        })?;

        engine.upsert_document(ArtifactDocument {
            id: "plan-55".to_owned(),
            title: "GPUI Artifact Viewer".to_owned(),
            kind: ArtifactKind::ImplementationPlan,
            revision: 1,
            blocks: vec![
                ArtifactBlock::Heading {
                    level: 1,
                    text: "Plan".to_owned(),
                },
                ArtifactBlock::ChecklistItem {
                    id: "step-1".to_owned(),
                    text: "Wire shaders".to_owned(),
                    checked: false,
                },
                ArtifactBlock::Paragraph {
                    text: "Extra block past frame budget".to_owned(),
                },
            ],
            comments: Vec::new(),
        });
        engine.set_view_mode(ArtifactViewMode::SplitWithComments);

        let comment_id = engine.submit_comment_draft(
            "reviewer",
            CommentDraft {
                artifact_id: "plan-55".to_owned(),
                anchor: AnchorSpan {
                    start_line: 3,
                    end_line: 5,
                    text_quote: None,
                },
                body: "Verify clip rect".to_owned(),
            },
        )?;
        assert!(engine.submit_review_decision("plan-55", ReviewDecision::Approved).is_err());

        engine.set_comment_status("plan-55", comment_id, CommentStatus::Resolved)?;
        engine.toggle_checklist("plan-55", "step-1")?;
        let verdict = engine.submit_review_decision("plan-55", ReviewDecision::Approved)?;
        assert!(matches!(
            verdict,
            ArtifactReviewAction::SubmitDecision {
                decision: ReviewDecision::Approved,
                open_comment_count: 0,
                ..
            }
        ));

        let slice = engine.build_render_slice(&ArtifactFilterOptions::default())?;
        assert!(slice.truncated_by_budget);
        assert_eq!(slice.visible_blocks.len(), 2);
        assert!(slice.visible_comments.is_empty());
        Ok(())
    }
}
