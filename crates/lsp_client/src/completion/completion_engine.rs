//! LSP 3.17 completion filtering, fuzzy ranking, and snippet placeholder expansion.

use serde::{Deserialize, Serialize};
use tracing::debug;

/// Subset of LSP `CompletionItemKind` values displayed in the autocomplete popup.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompletionKind {
    Function,
    Method,
    Struct,
    Field,
    Variable,
    Keyword,
    Module,
    Snippet,
}

/// Normalized completion candidate returned from an LSP server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletionCandidate {
    pub label: String,
    pub kind: CompletionKind,
    pub detail: Option<String>,
    pub insert_text: String,
    pub sort_text: Option<String>,
    pub is_snippet: bool,
}

/// Resolved text insertion and final caret offset emitted after expanding a completion snippet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpandedCompletion {
    pub text: String,
    /// Relative UTF-8 byte offset inside `text` where the caret should land.
    pub cursor_offset: usize,
}

/// Filters, scores, and expands LSP completion lists without blocking the UI thread.
#[derive(Debug, Default, Clone, Copy)]
pub struct CompletionEngine;

impl CompletionEngine {
    /// Creates a new [`CompletionEngine`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Fuzzy-filters and ranks candidates matching `prefix`, capped at `max_items`.
    #[must_use]
    pub fn rank<'a>(
        &self,
        candidates: &'a [CompletionCandidate],
        prefix: &str,
        max_items: usize,
    ) -> Vec<&'a CompletionCandidate> {
        if max_items == 0 {
            return Vec::new();
        }
        let needle = prefix.trim().to_lowercase();
        if needle.is_empty() {
            let mut list: Vec<&CompletionCandidate> = candidates.iter().collect();
            list.sort_by(|a, b| {
                let sa = a.sort_text.as_deref().unwrap_or(a.label.as_str());
                let sb = b.sort_text.as_deref().unwrap_or(b.label.as_str());
                sa.cmp(sb).then_with(|| a.label.cmp(&b.label))
            });
            list.truncate(max_items);
            return list;
        }

        let mut scored: Vec<(i32, &'a CompletionCandidate)> = candidates
            .iter()
            .filter_map(|item| {
                let score = score_candidate(&item.label.to_lowercase(), &needle)?;
                Some((score, item))
            })
            .collect();
        scored.sort_by(|a, b| {
            b.0.cmp(&a.0)
                .then_with(|| a.1.label.len().cmp(&b.1.label.len()))
                .then_with(|| a.1.label.cmp(&b.1.label))
        });
        scored.truncate(max_items);
        debug!(
            target: "lsp_client",
            input = candidates.len(),
            matched = scored.len(),
            "ranked LSP completion items"
        );
        scored.into_iter().map(|(_, item)| item).collect()
    }

    /// Expands simple LSP snippet tokens (`${1:default}`, `$1`, `$0`) into insertable text.
    #[must_use]
    pub fn expand_snippet(&self, candidate: &CompletionCandidate) -> ExpandedCompletion {
        if !candidate.is_snippet {
            let len = candidate.insert_text.len();
            return ExpandedCompletion {
                text: candidate.insert_text.clone(),
                cursor_offset: len,
            };
        }

        let src = candidate.insert_text.as_str();
        let mut out = String::with_capacity(src.len());
        let mut cursor_offset: Option<usize> = None;
        let mut i = 0usize;

        while i < src.len() {
            let rest = &src[i..];
            if let Some(after_brace) = rest.strip_prefix("${") {
                if let Some(close_rel) = after_brace.find('}') {
                    let inner = &after_brace[..close_rel];
                    let (idx_part, default_text) = match inner.split_once(':') {
                        Some((n, def)) => (n, def),
                        None => (inner, ""),
                    };
                    if idx_part == "1" || idx_part == "0" {
                        if cursor_offset.is_none() {
                            cursor_offset = Some(out.len());
                        }
                    }
                    out.push_str(default_text);
                    i += 2 + close_rel + 1;
                    continue;
                }
            }
            if let Some(after_dollar) = rest.strip_prefix('$') {
                let digits_len = after_dollar
                    .bytes()
                    .take_while(|b| b.is_ascii_digit())
                    .count();
                if digits_len > 0 {
                    let idx_str = &after_dollar[..digits_len];
                    if (idx_str == "0" || idx_str == "1") && cursor_offset.is_none() {
                        cursor_offset = Some(out.len());
                    }
                    i += 1 + digits_len;
                    continue;
                }
            }
            if let Some(ch) = rest.chars().next() {
                out.push(ch);
                i += ch.len_utf8();
            } else {
                break;
            }
        }

        let final_cursor = cursor_offset.unwrap_or(out.len());
        ExpandedCompletion {
            text: out,
            cursor_offset: final_cursor,
        }
    }
}

fn score_candidate(label: &str, needle: &str) -> Option<i32> {
    if label == needle {
        return Some(200);
    }
    if label.starts_with(needle) {
        return Some(150);
    }
    if let Some(pos) = label.find(needle) {
        return Some(100 - i32::try_from(pos.min(50)).unwrap_or(50));
    }
    let mut chars = label.chars().enumerate();
    let mut score = 0i32;
    let mut prev: Option<usize> = None;
    for target in needle.chars() {
        let (pos, _) = chars.find(|(_, ch)| *ch == target)?;
        score += match prev {
            Some(p) if pos == p + 1 => 4,
            _ => 1,
        };
        prev = Some(pos);
    }
    Some(score)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_prefix_matches_and_expands_snippets() {
        let engine = CompletionEngine::new();
        let items = vec![
            CompletionCandidate {
                label: "my_push_value".to_owned(),
                kind: CompletionKind::Method,
                detail: None,
                insert_text: "my_push_value".to_owned(),
                sort_text: None,
                is_snippet: false,
            },
            CompletionCandidate {
                label: "push".to_owned(),
                kind: CompletionKind::Method,
                detail: Some("fn push(&mut self, v: T)".to_owned()),
                insert_text: "push(${1:value})$0".to_owned(),
                sort_text: None,
                is_snippet: true,
            },
        ];

        let ranked = engine.rank(&items, "pus", 5);
        assert_eq!(ranked[0].label, "push");

        let expanded = engine.expand_snippet(ranked[0]);
        assert_eq!(expanded.text, "push(value)");
        assert_eq!(expanded.cursor_offset, 5);
    }
}
