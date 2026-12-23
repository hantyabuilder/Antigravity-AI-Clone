//! Module `agent_orchestrator::artifacts::artifacts_types`.
//!
//! Domain responsibility: agent-produced Markdown plans, walkthroughs, QA
//! summaries, revision versioning, and approval lifecycle metadata.

use serde::{Deserialize, Serialize};

use crate::error::{AgentOrchestratorError, Result};

/// Semantic category of an orchestrator-generated session artifact.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionArtifactKind {
    TaskChecklist,
    ImplementationPlan,
    WalkthroughSummary,
    QaVerificationReport,
    DiffDigest,
}

/// Approval state of an artifact requiring user review before execution proceeds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactApprovalState {
    #[default]
    Draft,
    AwaitingReview,
    Approved,
    ChangesRequested,
}

/// Versioned metadata header describing an artifact persisted inside `.agents/artifacts/`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionArtifactMeta {
    pub artifact_id: String,
    pub task_id: String,
    pub kind: SessionArtifactKind,
    pub relative_path: String,
    pub title: String,
    pub revision: u32,
    pub approval: ArtifactApprovalState,
    pub updated_at_ms: u64,
    pub content_bytes: usize,
}

impl SessionArtifactMeta {
    /// Validates non-empty IDs, relative `.md` path safety, and positive revision numbers.
    pub fn validate(&self) -> Result<()> {
        if self.artifact_id.trim().is_empty()
            || self.task_id.trim().is_empty()
            || self.title.trim().is_empty()
        {
            return Err(AgentOrchestratorError::InvalidState(
                "artifact_id, task_id, and title cannot be empty".to_owned(),
            ));
        }
        if self.relative_path.trim().is_empty() || self.relative_path.contains("..") {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "artifact relative_path '{}' is invalid",
                self.relative_path
            )));
        }
        if self.revision == 0 {
            return Err(AgentOrchestratorError::InvalidState(
                "artifact revision must start at 1".to_owned(),
            ));
        }
        Ok(())
    }

    /// Returns `true` when user sign-off is required before downstream Coder tasks unlock.
    #[must_use]
    pub const fn blocks_execution(&self) -> bool {
        matches!(self.kind, SessionArtifactKind::ImplementationPlan)
            && !matches!(self.approval, ArtifactApprovalState::Approved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_artifact_metadata_and_plan_approval_gates() -> Result<()> {
        let mut plan = SessionArtifactMeta {
            artifact_id: "art-plan-1".to_owned(),
            task_id: "mission-64".to_owned(),
            kind: SessionArtifactKind::ImplementationPlan,
            relative_path: ".agents/artifacts/plan.md".to_owned(),
            title: "Implementation Plan".to_owned(),
            revision: 1,
            approval: ArtifactApprovalState::AwaitingReview,
            updated_at_ms: 10_000,
            content_bytes: 2_048,
        };
        plan.validate()?;
        assert!(plan.blocks_execution());

        plan.approval = ArtifactApprovalState::Approved;
        assert!(!plan.blocks_execution());
        Ok(())
    }
}
