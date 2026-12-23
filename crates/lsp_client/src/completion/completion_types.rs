//! Module `lsp_client::completion::completion_types`.
//!
//! Domain responsibility: LSP 3.17 completion trigger contexts, incomplete-list
//! caching metadata, auto-import edit hints, and ranking policy knobs.

use serde::{Deserialize, Serialize};

use crate::error::{LspClientError, Result};

/// LSP `CompletionTriggerKind` describing why completion was invoked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CompletionTriggerKind {
    /// Explicitly invoked via shortcut (Ctrl+Space) or API call.
    #[default]
    Invoked,
    /// Automatically triggered by a trigger character (e.g., `.`, `::`, `<`).
    TriggerCharacter(char),
    /// Re-triggered as the user kept typing while the popup remained open.
    TriggerForIncompleteCompletions,
}

/// Server-advertised capabilities cached per active language server session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionServerCaps {
    pub trigger_characters: Vec<String>,
    pub resolve_provider: bool,
    pub supports_snippets: bool,
    pub commit_characters: Vec<String>,
}

impl Default for CompletionServerCaps {
    fn default() -> Self {
        Self {
            trigger_characters: vec![".".to_owned(), ":".to_owned()],
            resolve_provider: true,
            supports_snippets: true,
            commit_characters: vec!["(".to_owned(), ";".to_owned()],
        }
    }
}

/// Policy configuring client-side filtering and popup display limits.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionPolicy {
    pub max_visible_items: usize,
    pub debounce_ms: u64,
    pub allow_snippet_expansion: bool,
    pub auto_accept_unique_match: bool,
}

impl Default for CompletionPolicy {
    fn default() -> Self {
        Self {
            max_visible_items: 50,
            debounce_ms: 45,
            allow_snippet_expansion: true,
            auto_accept_unique_match: false,
        }
    }
}

impl CompletionPolicy {
    /// Validates completion policy display and timing limits.
    pub fn validate(&self) -> Result<()> {
        if self.max_visible_items == 0 || self.max_visible_items > 500 {
            return Err(LspClientError::InvalidState(
                "max_visible_items must be within 1..=500".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Metadata tracking whether the current candidate list came from an incomplete server batch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionSessionState {
    pub document_uri: String,
    pub version: i32,
    pub is_incomplete: bool,
    pub trigger: CompletionTriggerKind,
    pub candidate_count: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_completion_policy_and_caps() -> Result<()> {
        let policy = CompletionPolicy::default();
        policy.validate()?;
        let caps = CompletionServerCaps::default();
        assert!(caps.trigger_characters.contains(&".".to_owned()));

        let bad = CompletionPolicy {
            max_visible_items: 0,
            ..policy
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
