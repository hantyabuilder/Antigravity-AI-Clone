//! Module `editor_core::ghost_text::prefix_match`.
//!
//! Domain responsibility: keystroke-by-keystroke prefix matching allowing active
//! ghost-text suggestions to survive typing-ahead without re-querying the LLM.

use serde::{Deserialize, Serialize};

use super::suggestion::GhostSuggestion;

/// Policy governing how typed text is compared against pending ghost text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PrefixMatchPolicy {
    pub ignore_leading_indent_shift: bool,
    pub invalidate_on_mismatch: bool,
    pub max_accepted_bytes: usize,
}

/// Outcome of matching newly typed user input against a pending ghost suggestion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrefixMatchOutcome {
    /// Typed string matched the start of the suggestion; display `remaining`.
    Advanced {
        consumed_bytes: usize,
        remaining: GhostSuggestion,
    },
    /// Typed string completed the entire suggestion cleanly.
    FullyConsumed { consumed_bytes: usize },
    /// Typed string diverged from the suggestion text.
    Diverged,
}

/// Advances `suggestion` if `typed_text` matches its prefix starting at `anchor_byte`.
#[must_use]
pub fn match_typed_prefix(
    suggestion: &GhostSuggestion,
    typed_text: &str,
    new_doc_version: u64,
    policy: PrefixMatchPolicy,
) -> PrefixMatchOutcome {
    if typed_text.is_empty() {
        return PrefixMatchOutcome::Advanced {
            consumed_bytes: 0,
            remaining: suggestion.clone(),
        };
    }

    if policy.max_accepted_bytes > 0 && typed_text.len() > policy.max_accepted_bytes {
        return PrefixMatchOutcome::Diverged;
    }

    if suggestion.text.starts_with(typed_text) {
        let consumed = typed_text.len();
        let rest = &suggestion.text[consumed..];
        if rest.is_empty() {
            return PrefixMatchOutcome::FullyConsumed {
                consumed_bytes: consumed,
            };
        }
        let mut next = suggestion.clone();
        next.doc_version = new_doc_version;
        next.anchor_byte = next.anchor_byte.saturating_add(consumed);
        next.text = rest.to_owned();
        return PrefixMatchOutcome::Advanced {
            consumed_bytes: consumed,
            remaining: next,
        };
    }

    if policy.ignore_leading_indent_shift && typed_text.trim().is_empty() {
        let trimmed_sugg = suggestion.text.trim_start_matches([' ', '\t']);
        if trimmed_sugg.is_empty() {
            return PrefixMatchOutcome::Diverged;
        }
        let mut next = suggestion.clone();
        next.doc_version = new_doc_version;
        next.anchor_byte = next.anchor_byte.saturating_add(typed_text.len());
        return PrefixMatchOutcome::Advanced {
            consumed_bytes: 0,
            remaining: next,
        };
    }

    PrefixMatchOutcome::Diverged
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Result;
    use crate::ghost_text::suggestion::SuggestionSource;

    #[test]
    fn advances_and_consumes_ghost_suggestion_as_user_types() -> Result<()> {
        let sugg = GhostSuggestion::new(
            1,
            10,
            40,
            "unwrap_or_default()",
            SuggestionSource::LocalFim,
            "qwen2.5-coder",
            18,
        )?;
        let policy = PrefixMatchPolicy::default();

        match match_typed_prefix(&sugg, "unwrap", 11, policy) {
            PrefixMatchOutcome::Advanced {
                consumed_bytes,
                remaining,
            } => {
                assert_eq!(consumed_bytes, 6);
                assert_eq!(remaining.anchor_byte, 46);
                assert_eq!(remaining.text, "_or_default()");
                assert_eq!(
                    match_typed_prefix(&remaining, "_or_default()", 12, policy),
                    PrefixMatchOutcome::FullyConsumed { consumed_bytes: 13 }
                );
            }
            _ => panic!("expected PrefixMatchOutcome::Advanced"),
        }

        assert_eq!(
            match_typed_prefix(&sugg, "expect(", 11, policy),
            PrefixMatchOutcome::Diverged
        );
        Ok(())
    }
}
