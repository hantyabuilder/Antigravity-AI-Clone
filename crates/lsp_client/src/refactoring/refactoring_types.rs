//! Module `lsp_client::refactoring::refactoring_types`.
//!
//! Domain responsibility: LSP `WorkspaceEdit` text edit descriptors, code-action
//! quick-fix metadata, symbol rename plans, and conflict-free edit validation.

use serde::{Deserialize, Serialize};

use crate::diagnostics::diagnostics_store::LspRange;
use crate::error::{LspClientError, Result};

/// Category of automated LSP code action or refactor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RefactorKind {
    QuickFix,
    OrganizeImports,
    ExtractFunction,
    InlineSymbol,
    RenameSymbol,
}

/// Single document text replacement within an LSP `WorkspaceEdit`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DocumentTextEdit {
    pub uri: String,
    pub range: LspRange,
    pub new_text: String,
}

impl DocumentTextEdit {
    /// Validates non-empty target URI and non-inverted [`LspRange`] coordinates.
    pub fn validate(&self) -> Result<()> {
        if self.uri.trim().is_empty() {
            return Err(LspClientError::InvalidState(
                "document text edit uri cannot be empty".to_owned(),
            ));
        }
        if self.range.end < self.range.start {
            return Err(LspClientError::InvalidState(format!(
                "document text edit range for '{}' is inverted",
                self.uri
            )));
        }
        Ok(())
    }

    /// Returns `true` if `self` and `other` target the same URI with overlapping spans.
    #[must_use]
    pub fn overlaps(&self, other: &Self) -> bool {
        if self.uri != other.uri {
            return false;
        }
        self.range.start < other.range.end && other.range.start < self.range.end
    }
}

/// Validated multi-file refactor bundle ready to apply atomically inside `editor_core`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceEditPlan {
    pub title: String,
    pub kind: RefactorKind,
    pub edits: Vec<DocumentTextEdit>,
    pub preferred: bool,
}

impl WorkspaceEditPlan {
    /// Validates all component text edits and verifies no two edits overlap on the same file.
    pub fn validate(&self) -> Result<()> {
        if self.title.trim().is_empty() {
            return Err(LspClientError::InvalidState(
                "workspace edit plan title cannot be empty".to_owned(),
            ));
        }
        for edit in &self.edits {
            edit.validate()?;
        }
        for (idx, left) in self.edits.iter().enumerate() {
            for right in self.edits.iter().skip(idx + 1) {
                if left.overlaps(right) {
                    return Err(LspClientError::InvalidState(format!(
                        "overlapping workspace edits detected in '{}'",
                        left.uri
                    )));
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diagnostics::diagnostics_store::LspPosition;

    #[test]
    fn validates_workspace_edit_plans_and_detects_overlaps() -> Result<()> {
        let edit_a = DocumentTextEdit {
            uri: "file:///src/main.rs".to_owned(),
            range: LspRange {
                start: LspPosition { line: 4, character: 4 },
                end: LspPosition { line: 4, character: 10 },
            },
            new_text: "renamed".to_owned(),
        };
        let edit_b = DocumentTextEdit {
            uri: "file:///src/main.rs".to_owned(),
            range: LspRange {
                start: LspPosition { line: 8, character: 0 },
                end: LspPosition { line: 8, character: 6 },
            },
            new_text: "renamed".to_owned(),
        };

        let ok_plan = WorkspaceEditPlan {
            title: "Rename local symbol".to_owned(),
            kind: RefactorKind::RenameSymbol,
            edits: vec![edit_a.clone(), edit_b],
            preferred: true,
        };
        ok_plan.validate()?;

        let overlapping = DocumentTextEdit {
            range: LspRange {
                start: LspPosition { line: 4, character: 8 },
                end: LspPosition { line: 4, character: 15 },
            },
            ..edit_a.clone()
        };
        let bad_plan = WorkspaceEditPlan {
            edits: vec![edit_a, overlapping],
            ..ok_plan
        };
        assert!(bad_plan.validate().is_err());
        Ok(())
    }
}
