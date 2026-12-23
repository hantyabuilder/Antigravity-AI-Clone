//! Module `editor_core::ghost_text::suggestion`.
//!
//! Domain responsibility: typed inline completion suggestion records,
//! stale-prefix matching against active typing, and word/line partial acceptance.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Provenance explaining how an inline suggestion was produced.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SuggestionSource {
    LocalFim,
    CloudFim,
    Snippet,
    Cache,
}

/// Active ghost-text suggestion anchored at a specific document version and byte offset.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GhostSuggestion {
    pub id: u64,
    pub doc_version: u64,
    pub anchor_byte: usize,
    pub text: String,
    pub source: SuggestionSource,
    pub model_id: String,
    pub latency_ms: u32,
}

/// Result of advancing a suggestion by user keystrokes or partial accept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcceptedPrefix {
    pub accepted_text: String,
    pub remaining: Option<GhostSuggestion>,
}

impl GhostSuggestion {
    /// Creates a validated non-empty ghost suggestion.
    pub fn new(
        id: u64,
        doc_version: u64,
        anchor_byte: usize,
        text: impl Into<String>,
        source: SuggestionSource,
        model_id: impl Into<String>,
        latency_ms: u32,
    ) -> Result<Self> {
        let text = text.into();
        if text.is_empty() {
            return Err(EditorCoreError::InvalidState(
                "ghost suggestion text must not be empty".to_owned(),
            ));
        }
        debug!(target: "editor_core", id, doc_version, len = text.len(), "created GhostSuggestion");
        Ok(Self {
            id,
            doc_version,
            anchor_byte,
            text,
            source,
            model_id: model_id.into(),
            latency_ms,
        })
    }

    /// Returns true if the suggestion spans multiple lines.
    #[must_use]
    pub fn is_multiline(&self) -> bool {
        self.text.contains('\n')
    }

    /// Returns the first-line preview slice for inline phantom rendering.
    #[must_use]
    pub fn first_line(&self) -> &str {
        self.text.split('\n').next().unwrap_or(&self.text)
    }

    /// Matches newly typed characters against the head of the suggestion,
    /// returning the remaining suggestion if the prefix matches.
    #[must_use]
    pub fn advance_typed(&self, typed: &str, new_doc_version: u64) -> Option<Self> {
        let rest = self.text.strip_prefix(typed)?;
        if rest.is_empty() {
            return None;
        }
        Some(Self {
            id: self.id,
            doc_version: new_doc_version,
            anchor_byte: self.anchor_byte.saturating_add(typed.len()),
            text: rest.to_owned(),
            source: self.source,
            model_id: self.model_id.clone(),
            latency_ms: self.latency_ms,
        })
    }

    /// Consumes the next logical word (or whitespace run) from the suggestion.
    #[must_use]
    pub fn accept_next_word(&self, new_doc_version: u64) -> AcceptedPrefix {
        let mut end = 0usize;
        let mut seen_non_ws = false;
        for (idx, ch) in self.text.char_indices() {
            if ch == '\n' {
                if idx == 0 {
                    end = ch.len_utf8();
                } else {
                    end = idx;
                }
                break;
            }
            if ch.is_whitespace() {
                if seen_non_ws {
                    end = idx;
                    break;
                }
                end = idx + ch.len_utf8();
            } else if ch.is_alphanumeric() || ch == '_' {
                seen_non_ws = true;
                end = idx + ch.len_utf8();
            } else {
                if seen_non_ws {
                    end = idx;
                } else {
                    end = idx + ch.len_utf8();
                }
                break;
            }
        }
        if end == 0 {
            end = self.text.len();
        }
        let accepted = self.text[..end].to_owned();
        let rest = &self.text[end..];
        let remaining = if rest.is_empty() {
            None
        } else {
            Some(Self {
                id: self.id,
                doc_version: new_doc_version,
                anchor_byte: self.anchor_byte.saturating_add(accepted.len()),
                text: rest.to_owned(),
                source: self.source,
                model_id: self.model_id.clone(),
                latency_ms: self.latency_ms,
            })
        };
        AcceptedPrefix {
            accepted_text: accepted,
            remaining,
        }
    }

    /// Consumes up through the current line (or trailing newline if already at EOL).
    #[must_use]
    pub fn accept_next_line(&self, new_doc_version: u64) -> AcceptedPrefix {
        let end = match self.text.find('\n') {
            Some(0) => 1,
            Some(idx) => idx,
            None => self.text.len(),
        };
        let accepted = self.text[..end].to_owned();
        let rest = &self.text[end..];
        let remaining = if rest.is_empty() {
            None
        } else {
            Some(Self {
                id: self.id,
                doc_version: new_doc_version,
                anchor_byte: self.anchor_byte.saturating_add(accepted.len()),
                text: rest.to_owned(),
                source: self.source,
                model_id: self.model_id.clone(),
                latency_ms: self.latency_ms,
            })
        };
        AcceptedPrefix {
            accepted_text: accepted,
            remaining,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advances_on_matching_typing_and_accepts_partial_word() -> Result<()> {
        let s = GhostSuggestion::new(
            1,
            10,
            42,
            "unwrap_or_default()\n    .clone()",
            SuggestionSource::LocalFim,
            "qwen-coder",
            35,
        )?;
        assert!(s.is_multiline());
        assert_eq!(s.first_line(), "unwrap_or_default()");

        let after_type = s.advance_typed("unwrap_", 11);
        assert_eq!(
            after_type.as_ref().map(|x| x.text.as_str()),
            Some("or_default()\n    .clone()")
        );

        let word = s.accept_next_word(12);
        assert_eq!(word.accepted_text, "unwrap_or_default");
        assert_eq!(
            word.remaining.as_ref().map(|r| r.text.as_str()),
            Some("()\n    .clone()")
        );

        let line = s.accept_next_line(13);
        assert_eq!(line.accepted_text, "unwrap_or_default()");
        Ok(())
    }
}
