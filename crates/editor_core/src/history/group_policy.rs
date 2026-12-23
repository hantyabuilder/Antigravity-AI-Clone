//! Module `editor_core::history::group_policy`.
//!
//! Domain responsibility: deterministic undo-group boundary policies separating
//! user typing bursts, paste blocks, multi-cursor refactorings, and AI agent
//! edits so undo never accidentally collapses unrelated intents.

use serde::{Deserialize, Serialize};

/// Origin class attached to every editor mutation before grouping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EditSourceKind {
    UserTyping,
    UserDelete,
    ClipboardPaste,
    LspFormatOrCodeAction,
    AgentPatch,
}

/// Decision produced when evaluating whether a new edit extends the open undo group.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupDecision {
    MergeWithOpenGroup,
    SealAndStartNewGroup,
}

/// Policy tuning undo transaction merging across edit sources and timing gaps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UndoGroupPolicy {
    pub merge_window_ms: u64,
    pub max_edits_per_group: usize,
    pub isolate_pastes: bool,
    pub isolate_agent_patches: bool,
}

impl Default for UndoGroupPolicy {
    fn default() -> Self {
        Self {
            merge_window_ms: 500,
            max_edits_per_group: 64,
            isolate_pastes: true,
            isolate_agent_patches: true,
        }
    }
}

impl UndoGroupPolicy {
    /// Evaluates whether an incoming mutation merges into the currently open undo group.
    #[must_use]
    pub const fn decide(
        self,
        open_source: EditSourceKind,
        incoming_source: EditSourceKind,
        elapsed_ms: u64,
        open_group_len: usize,
        contiguous_offset: bool,
    ) -> GroupDecision {
        if open_group_len >= self.max_edits_per_group {
            return GroupDecision::SealAndStartNewGroup;
        }

        if matches!(incoming_source, EditSourceKind::ClipboardPaste) && self.isolate_pastes {
            return GroupDecision::SealAndStartNewGroup;
        }

        if matches!(incoming_source, EditSourceKind::AgentPatch) && self.isolate_agent_patches {
            return GroupDecision::SealAndStartNewGroup;
        }

        if !matches!(
            (open_source, incoming_source),
            (EditSourceKind::UserTyping, EditSourceKind::UserTyping)
                | (EditSourceKind::UserDelete, EditSourceKind::UserDelete)
        ) {
            return GroupDecision::SealAndStartNewGroup;
        }

        if !contiguous_offset || elapsed_ms > self.merge_window_ms {
            return GroupDecision::SealAndStartNewGroup;
        }

        GroupDecision::MergeWithOpenGroup
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contiguous_typing_within_window_merges() {
        let policy = UndoGroupPolicy::default();
        assert_eq!(
            policy.decide(EditSourceKind::UserTyping, EditSourceKind::UserTyping, 120, 4, true),
            GroupDecision::MergeWithOpenGroup
        );
        assert_eq!(
            policy.decide(EditSourceKind::UserTyping, EditSourceKind::UserTyping, 900, 4, true),
            GroupDecision::SealAndStartNewGroup
        );
    }

    #[test]
    fn agent_patches_and_pastes_seal_immediately() {
        let policy = UndoGroupPolicy::default();
        assert_eq!(
            policy.decide(EditSourceKind::UserTyping, EditSourceKind::AgentPatch, 10, 1, true),
            GroupDecision::SealAndStartNewGroup
        );
        assert_eq!(
            policy.decide(EditSourceKind::UserTyping, EditSourceKind::ClipboardPaste, 10, 1, true),
            GroupDecision::SealAndStartNewGroup
        );
    }
}
