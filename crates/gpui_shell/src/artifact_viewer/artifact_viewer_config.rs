//! Module `gpui_shell::artifact_viewer::artifact_viewer_config`.
//!
//! Domain responsibility: Artifact Viewer pane layout defaults, render budgets,
//! Mermaid diagram toggles, and review-comment behavior settings.

use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::artifact_viewer::artifact_viewer_types::{ArtifactRenderBudget, ArtifactViewMode};

/// User and runtime preferences controlling the interactive Artifact Viewer panel.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ArtifactViewerConfig {
    pub default_view_mode: ArtifactViewMode,
    pub render_budget: ArtifactRenderBudget,
    pub show_line_numbers: bool,
    pub render_mermaid_diagrams: bool,
    pub block_approval_with_open_comments: bool,
}

impl Default for ArtifactViewerConfig {
    fn default() -> Self {
        Self {
            default_view_mode: ArtifactViewMode::SplitWithComments,
            render_budget: ArtifactRenderBudget::default(),
            show_line_numbers: true,
            render_mermaid_diagrams: true,
            block_approval_with_open_comments: true,
        }
    }
}

impl ArtifactViewerConfig {
    /// Validates nested GPU [`ArtifactRenderBudget`] bounds.
    pub fn validate(&self) -> Result<()> {
        self.render_budget.validate()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_artifact_viewer_config() -> Result<()> {
        ArtifactViewerConfig::default().validate()?;
        let bad = ArtifactViewerConfig {
            render_budget: ArtifactRenderBudget {
                max_blocks_per_frame: 0,
                ..ArtifactRenderBudget::default()
            },
            ..ArtifactViewerConfig::default()
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
