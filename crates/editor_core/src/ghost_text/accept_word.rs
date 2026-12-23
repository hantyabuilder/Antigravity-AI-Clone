//! Module `editor_core::ghost_text::accept_word`.
//!
//! Domain responsibility: partial inline completion acceptance (`Ctrl+Right` word
//! acceptance and `Cmd+Right` / line-by-line acceptance) over active [`GhostSuggestion`]
//! instances without discarding the remainder of the model prediction.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::ghost_text::suggestion::{AcceptedPrefix, GhostSuggestion};

/// Granularity requested when partially accepting an active inline completion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PartialAcceptGranularity {
    /// Accept up through the next identifier/punctuation word boundary.
    NextWord,
    /// Accept through the end of the current completion line (or trailing `\n`).
    NextLine,
    /// Accept the entire remaining ghost suggestion.
    All,
}

/// Computes the byte split index inside `text` for one [`PartialAcceptGranularity`] step.
#[must_use]
pub fn compute_partial_accept_split(text: &str, mode: PartialAcceptGranularity) -> usize {
    if text.is_empty() {
        return 0;
    }
    match mode {
        PartialAcceptGranularity::All => text.len(),
        PartialAcceptGranularity::NextLine => match text.find('\n') {
            Some(pos) => pos + 1,
            None => text.len(),
        },
        PartialAcceptGranularity::NextWord => next_word_boundary_byte(text),
    }
}

/// Partially accepts `suggestion` at `mode` granularity and updates `doc_version` + `anchor_byte`.
#[must_use]
pub fn accept_partial_suggestion(
    suggestion: &GhostSuggestion,
    mode: PartialAcceptGranularity,
    new_doc_version: u64,
) -> AcceptedPrefix {
    let split = compute_partial_accept_split(&suggestion.text, mode);
    let accepted_text = suggestion.text[..split].to_owned();
    let rest = &suggestion.text[split..];

    let remaining = if rest.is_empty() {
        None
    } else {
        Some(GhostSuggestion {
            id: suggestion.id,
            doc_version: new_doc_version,
            anchor_byte: suggestion.anchor_byte.saturating_add(split),
            text: rest.to_owned(),
            source: suggestion.source,
            model_id: suggestion.model_id.clone(),
            latency_ms: suggestion.latency_ms,
        })
    };

    debug!(
        target: "editor_core",
        mode = ?mode,
        accepted_bytes = split,
        has_remaining = remaining.is_some(),
        "partially accepted GhostSuggestion"
    );

    AcceptedPrefix {
        accepted_text,
        remaining,
    }
}

fn next_word_boundary_byte(text: &str) -> usize {
    let mut chars = text.char_indices().peekable();
    let Some((first_idx, first_ch)) = chars.next() else {
        return 0;
    };

    // Consume leading horizontal whitespace + following identifier token as one unit.
    if first_ch == '\n' {
        return first_idx + first_ch.len_utf8();
    }

    if first_ch.is_whitespace() {
        while let Some(&(_, ch)) = chars.peek() {
            if ch.is_whitespace() && ch != '\n' {
                chars.next();
            } else {
                break;
            }
        }
    }

    if let Some(&(_, next_ch)) = chars.peek() {
        if is_ident_char(next_ch) || (first_idx == 0 && is_ident_char(first_ch)) {
            while let Some(&(_, ch)) = chars.peek() {
                if is_ident_char(ch) {
                    chars.next();
                } else {
                    break;
                }
            }
        } else if first_idx > 0 || !first_ch.is_whitespace() {
            // Single punctuation/operator run if not whitespace-led.
            if !first_ch.is_whitespace() {
                while let Some(&(_, ch)) = chars.peek() {
                    if !ch.is_whitespace() && !is_ident_char(ch) {
                        chars.next();
                    } else {
                        break;
                    }
                }
            }
        }
    }

    chars.peek().map_or(text.len(), |&(idx, _)| idx)
}

const fn is_ident_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Result;
    use crate::ghost_text::suggestion::SuggestionSource;

    #[test]
    fn accepts_word_then_line_preserving_remaining_suggestion() -> Result<()> {
        let sugg = GhostSuggestion::new(
            1,
            1,
            0,
            "unwrap_or_default();\nreturn Ok(());",
            SuggestionSource::LocalFim,
            "qwen2.5-coder",
            25,
        )?;

        let step1 = accept_partial_suggestion(&sugg, PartialAcceptGranularity::NextWord, 2);
        assert_eq!(step1.accepted_text, "unwrap_or_default");
        let rem1 = step1
            .remaining
            .as_ref()
            .ok_or_else(|| crate::error::EditorCoreError::NotFound("expected remainder".to_owned()))?;
        assert_eq!(rem1.text, "();\nreturn Ok(());");

        let step2 = accept_partial_suggestion(rem1, PartialAcceptGranularity::NextLine, 3);
        assert_eq!(step2.accepted_text, "();\n");
        assert_eq!(
            step2.remaining.as_ref().map(|r| r.text.as_str()),
            Some("return Ok(());")
        );
        Ok(())
    }
}
