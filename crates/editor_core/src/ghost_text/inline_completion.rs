//! AI inline ghost-text completion state machine with partial acceptance support.

use serde::{Deserialize, Serialize};

/// Single completion candidate returned for the active cursor position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GhostSuggestion {
    pub id: String,
    pub insert_offset: usize,
    pub text: String,
    pub provider: String,
}

/// Manages active inline suggestions, cycling, suffix overlap trimming, and partial accepts.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct InlineCompletionState {
    candidates: Vec<GhostSuggestion>,
    active_index: usize,
}

impl InlineCompletionState {
    /// Creates an empty ghost-text state.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Installs fresh suggestions, trimming any overlapping text already after the cursor.
    pub fn show(&mut self, mut candidates: Vec<GhostSuggestion>, suffix_after_cursor: &str) {
        candidates.retain_mut(|cand| {
            let trimmed = trim_suffix_overlap(&cand.text, suffix_after_cursor);
            cand.text = trimmed;
            !cand.text.is_empty()
        });
        self.candidates = candidates;
        self.active_index = 0;
    }

    /// Returns the currently highlighted ghost suggestion, if any.
    #[must_use]
    pub fn active(&self) -> Option<&GhostSuggestion> {
        self.candidates.get(self.active_index)
    }

    /// Advances selection to the next candidate wrapping around cleanly.
    pub fn cycle_next(&mut self) {
        if !self.candidates.is_empty() {
            self.active_index = (self.active_index + 1) % self.candidates.len();
        }
    }

    /// Moves selection to the previous candidate wrapping around cleanly.
    pub fn cycle_prev(&mut self) {
        if !self.candidates.is_empty() {
            self.active_index = if self.active_index == 0 {
                self.candidates.len() - 1
            } else {
                self.active_index - 1
            };
        }
    }

    /// Accepts and removes the entire active suggestion.
    pub fn accept_all(&mut self) -> Option<String> {
        let text = self.active()?.text.clone();
        self.dismiss();
        Some(text)
    }

    /// Accepts the next line (including trailing newline when present) and retains the remainder.
    pub fn accept_line(&mut self) -> Option<String> {
        let suggestion = self.candidates.get_mut(self.active_index)?;
        let split_end = suggestion
            .text
            .find('\n')
            .map_or(suggestion.text.len(), |idx| idx + 1);
        let accepted = suggestion.text[..split_end].to_owned();
        suggestion.text.drain(..split_end);
        suggestion.insert_offset = suggestion.insert_offset.saturating_add(accepted.len());
        if suggestion.text.is_empty() {
            self.dismiss();
        }
        Some(accepted)
    }

    /// Accepts the next word token plus leading whitespace and retains the remainder.
    pub fn accept_word(&mut self) -> Option<String> {
        let suggestion = self.candidates.get_mut(self.active_index)?;
        let mut end = 0usize;
        let mut seen_non_ws = false;
        for (idx, ch) in suggestion.text.char_indices() {
            if ch.is_whitespace() {
                if seen_non_ws {
                    break;
                }
            } else {
                seen_non_ws = true;
            }
            end = idx + ch.len_utf8();
        }
        if end == 0 {
            return None;
        }
        let accepted = suggestion.text[..end].to_owned();
        suggestion.text.drain(..end);
        suggestion.insert_offset = suggestion.insert_offset.saturating_add(accepted.len());
        if suggestion.text.is_empty() {
            self.dismiss();
        }
        Some(accepted)
    }

    /// Clears all pending inline suggestions.
    pub fn dismiss(&mut self) {
        self.candidates.clear();
        self.active_index = 0;
    }
}

/// Removes the longest suffix of `suggestion` that already matches a prefix of `existing_suffix`.
#[must_use]
pub fn trim_suffix_overlap(suggestion: &str, existing_suffix: &str) -> String {
    if suggestion.is_empty() || existing_suffix.is_empty() {
        return suggestion.to_owned();
    }
    let max_overlap = suggestion.len().min(existing_suffix.len());
    for len in (1..=max_overlap).rev() {
        if !suggestion.is_char_boundary(suggestion.len() - len)
            || !existing_suffix.is_char_boundary(len)
        {
            continue;
        }
        if suggestion.ends_with(&existing_suffix[..len]) {
            return suggestion[..suggestion.len() - len].to_owned();
        }
    }
    suggestion.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_overlap_and_accepts_word_then_line() {
        let mut state = InlineCompletionState::new();
        state.show(
            vec![GhostSuggestion {
                id: "g1".to_owned(),
                insert_offset: 10,
                text: "let value = 42;\nreturn value;".to_owned(),
                provider: "llamacpp".to_owned(),
            }],
            "value;",
        );
        assert_eq!(state.accept_word().as_deref(), Some("let"));
        assert_eq!(state.accept_line().as_deref(), Some(" value = 42;\n"));
        assert_eq!(state.accept_all().as_deref(), Some("return "));
        assert!(state.active().is_none());
    }
}
