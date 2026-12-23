//! Module `editor_core::diff::whitespace_ignore`.
//!
//! Domain responsibility: configurable whitespace canonicalization for diff comparisons
//! (ignoring trailing spaces, leading indentation changes, or collapsing all runs of
//! horizontal whitespace) while keeping original source line indices intact.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};
use tracing::debug;

/// Strategy controlling how whitespace differences affect diff line equality.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum WhitespaceDiffMode {
    /// Exact byte-for-byte line matching.
    #[default]
    Exact,
    /// Strips trailing spaces and tabs from every line end.
    IgnoreTrailing,
    /// Collapses any run of spaces/tabs to a single ASCII space and trims ends.
    IgnoreAmount,
    /// Strips all spaces and tabs before comparing lines.
    IgnoreAll,
}

/// Normalizes a single line according to `mode`, borrowing zero-copy when unchanged.
#[must_use]
pub fn canonicalize_diff_line<'a>(line: &'a str, mode: WhitespaceDiffMode) -> Cow<'a, str> {
    match mode {
        WhitespaceDiffMode::Exact => Cow::Borrowed(line),
        WhitespaceDiffMode::IgnoreTrailing => {
            let trimmed = line.trim_end_matches([' ', '\t', '\r']);
            Cow::Borrowed(trimmed)
        }
        WhitespaceDiffMode::IgnoreAmount => {
            let mut out = String::with_capacity(line.len());
            let mut in_ws = false;
            for ch in line.trim_matches([' ', '\t', '\r']).chars() {
                if ch == ' ' || ch == '\t' {
                    if !in_ws {
                        out.push(' ');
                        in_ws = true;
                    }
                } else {
                    in_ws = false;
                    out.push(ch);
                }
            }
            if out == line {
                Cow::Borrowed(line)
            } else {
                Cow::Owned(out)
            }
        }
        WhitespaceDiffMode::IgnoreAll => {
            if !line.chars().any(|c| c == ' ' || c == '\t' || c == '\r') {
                return Cow::Borrowed(line);
            }
            let out: String = line
                .chars()
                .filter(|&c| c != ' ' && c != '\t' && c != '\r')
                .collect();
            Cow::Owned(out)
        }
    }
}

/// Line entry carrying both its canonical comparison key and original 0-based line number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanonicalDiffLine {
    pub original_line: usize,
    pub canonical_text: String,
    pub raw_text: String,
}

/// Compares two raw lines under `mode`.
#[must_use]
pub fn diff_lines_equal(a: &str, b: &str, mode: WhitespaceDiffMode) -> bool {
    canonicalize_diff_line(a, mode) == canonicalize_diff_line(b, mode)
}

/// Precomputes canonical comparison lines for `lines` under `mode`.
#[must_use]
pub fn prepare_diff_lines<'a, I>(lines: I, mode: WhitespaceDiffMode) -> Vec<CanonicalDiffLine>
where
    I: IntoIterator<Item = &'a str>,
{
    let prepared: Vec<CanonicalDiffLine> = lines
        .into_iter()
        .enumerate()
        .map(|(idx, raw)| CanonicalDiffLine {
            original_line: idx,
            canonical_text: canonicalize_diff_line(raw, mode).into_owned(),
            raw_text: raw.to_owned(),
        })
        .collect();
    debug!(
        target: "editor_core",
        mode = ?mode,
        lines = prepared.len(),
        "prepared canonical diff lines"
    );
    prepared
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonicalizes_whitespace_across_all_modes() {
        assert!(!diff_lines_equal("let x = 1;  ", "let x = 1;", WhitespaceDiffMode::Exact));
        assert!(diff_lines_equal("let x = 1;  ", "let x = 1;", WhitespaceDiffMode::IgnoreTrailing));
        assert!(diff_lines_equal("  let   x  = 1;\t", "let x = 1;", WhitespaceDiffMode::IgnoreAmount));
        assert!(diff_lines_equal("let x = 1;", "letx=1;", WhitespaceDiffMode::IgnoreAll));
        assert!(!diff_lines_equal("let x = 1;", "let y = 1;", WhitespaceDiffMode::IgnoreAll));
    }
}
