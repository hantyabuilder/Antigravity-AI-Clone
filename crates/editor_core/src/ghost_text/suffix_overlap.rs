//! Module `editor_core::ghost_text::suffix_overlap`.
//!
//! Domain responsibility: trimming redundant suffix overlap between FIM (Fill-in-the-Middle)
//! model ghost-text completions and existing buffer characters immediately after the cursor
//! (closing parentheses, semicolons, braces, or duplicated tail tokens).

use serde::{Deserialize, Serialize};
use tracing::debug;

/// Policy governing suffix overlap trimming for FIM ghost-text suggestions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SuffixOverlapConfig {
    pub min_overlap_bytes: usize,
    pub strip_redundant_closing_delims: bool,
    pub compare_single_line_only: bool,
}

impl Default for SuffixOverlapConfig {
    fn default() -> Self {
        Self {
            min_overlap_bytes: 1,
            strip_redundant_closing_delims: true,
            compare_single_line_only: true,
        }
    }
}

/// Result produced after trimming redundant suffix overlap from a ghost completion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrimmedGhostText {
    pub text: String,
    pub trimmed_suffix_bytes: usize,
}

/// Removes the longest non-empty suffix of `suggestion` that already matches the
/// prefix of `document_suffix` immediately following the cursor.
#[must_use]
pub fn trim_ghost_suffix_overlap(
    suggestion: &str,
    document_suffix: &str,
    config: SuffixOverlapConfig,
) -> TrimmedGhostText {
    if suggestion.is_empty() || document_suffix.is_empty() {
        return TrimmedGhostText {
            text: suggestion.to_owned(),
            trimmed_suffix_bytes: 0,
        };
    }

    let doc_window = if config.compare_single_line_only {
        document_suffix.split('\n').next().unwrap_or("")
    } else {
        document_suffix
    };

    if doc_window.is_empty() {
        return TrimmedGhostText {
            text: suggestion.to_owned(),
            trimmed_suffix_bytes: 0,
        };
    }

    let max_k = suggestion.len().min(doc_window.len());
    let mut best_k = 0usize;

    // Scan candidate byte boundary splits from longest possible overlap down to min_overlap_bytes.
    for (idx, _) in suggestion.char_indices().rev() {
        let overlap_len = suggestion.len() - idx;
        if overlap_len > max_k {
            break;
        }
        if overlap_len < config.min_overlap_bytes {
            continue;
        }
        let cand = &suggestion[idx..];
        if !config.strip_redundant_closing_delims
            && cand.chars().all(|c| matches!(c, ')' | ']' | '}' | ';' | ','))
        {
            continue;
        }
        if doc_window.starts_with(cand) {
            best_k = overlap_len;
        }
    }

    // Check full suggestion string overlap (`idx == 0`) explicitly as char_indices().rev() includes 0.
    let end = suggestion.len().saturating_sub(best_k);
    debug!(
        target: "editor_core",
        trimmed_bytes = best_k,
        "trimmed FIM ghost-text suffix overlap"
    );
    TrimmedGhostText {
        text: suggestion[..end].to_owned(),
        trimmed_suffix_bytes: best_k,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_duplicate_closing_parens_and_semicolon() {
        let out = trim_ghost_suffix_overlap(
            "foo(bar, baz);",
            ");\nnext_line();",
            SuffixOverlapConfig::default(),
        );
        assert_eq!(out.text, "foo(bar, baz");
        assert_eq!(out.trimmed_suffix_bytes, 2);
    }

    #[test]
    fn preserves_non_overlapping_completion() {
        let out = trim_ghost_suffix_overlap(
            "unwrap_or_default()",
            "\n}",
            SuffixOverlapConfig::default(),
        );
        assert_eq!(out.text, "unwrap_or_default()");
        assert_eq!(out.trimmed_suffix_bytes, 0);
    }
}
