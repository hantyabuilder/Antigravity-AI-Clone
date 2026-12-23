//! Module `editor_core::syntax::bracket_pairs`.
//!
//! Domain responsibility: delimiter matching (`()`, `[]`, `{}`), depth-colored
//! rainbow bracket spans, enclosing-pair lookup around the caret, and skipping
//! string/comment spans using [`HighlightMap`] scopes.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::syntax::highlight_map::{HighlightMap, HighlightScope};

/// Delimiter family paired by [`match_brackets`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BracketKind {
    Paren,
    Bracket,
    Brace,
}

/// Matched opening/closing delimiter pair with 0-based nesting depth for rainbow coloring.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct BracketPairSpan {
    pub kind: BracketKind,
    pub open_byte: usize,
    pub close_byte: usize,
    pub depth: usize,
}

/// Unmatched delimiter reported for syntax diagnostics or squiggle rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnmatchedBracket {
    pub kind: BracketKind,
    pub byte_offset: usize,
    pub is_closing: bool,
}

/// Complete bracket matching analysis for a buffer snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct BracketAnalysis {
    pub pairs: Vec<BracketPairSpan>,
    pub unmatched: Vec<UnmatchedBracket>,
}

impl BracketAnalysis {
    /// Finds the innermost [`BracketPairSpan`] enclosing or touching `cursor_byte`.
    #[must_use]
    pub fn pair_at_cursor(&self, cursor_byte: usize) -> Option<BracketPairSpan> {
        // Exact bracket hit takes top precedence.
        if let Some(exact) = self
            .pairs
            .iter()
            .find(|p| p.open_byte == cursor_byte || p.close_byte == cursor_byte)
        {
            return Some(*exact);
        }

        // Otherwise pick the tightest enclosing pair.
        self.pairs
            .iter()
            .filter(|p| p.open_byte < cursor_byte && cursor_byte <= p.close_byte)
            .min_by_key(|p| p.close_byte.saturating_sub(p.open_byte))
            .copied()
    }
}

/// Pairs delimiters in `text`, ignoring bytes inside `String` or `Comment` spans in `highlights`.
#[must_use]
pub fn match_brackets(text: &str, highlights: Option<&HighlightMap>) -> BracketAnalysis {
    let mut ignored_ranges: Vec<(usize, usize)> = highlights
        .map(|h| {
            h.resolve_range(0, text.len())
                .into_iter()
                .filter(|s| matches!(s.scope, HighlightScope::Comment | HighlightScope::String))
                .map(|s| (s.start_byte, s.end_byte))
                .collect()
        })
        .unwrap_or_default();
    ignored_ranges.sort_unstable();

    let mut stack: Vec<(BracketKind, usize)> = Vec::new();
    let mut pairs = Vec::new();
    let mut unmatched = Vec::new();
    let mut range_cursor = 0usize;

    for (idx, b) in text.bytes().enumerate() {
        while range_cursor < ignored_ranges.len() && ignored_ranges[range_cursor].1 <= idx {
            range_cursor += 1;
        }
        if let Some(&(s, e)) = ignored_ranges.get(range_cursor) {
            if idx >= s && idx < e {
                continue;
            }
        }

        if let Some(kind) = open_kind(b) {
            stack.push((kind, idx));
        } else if let Some(kind) = close_kind(b) {
            if let Some((top_kind, open_idx)) = stack.last().copied() {
                if top_kind == kind {
                    stack.pop();
                    pairs.push(BracketPairSpan {
                        kind,
                        open_byte: open_idx,
                        close_byte: idx,
                        depth: stack.len(),
                    });
                    continue;
                }
            }
            unmatched.push(UnmatchedBracket {
                kind,
                byte_offset: idx,
                is_closing: true,
            });
        }
    }

    for (kind, open_byte) in stack {
        unmatched.push(UnmatchedBracket {
            kind,
            byte_offset: open_byte,
            is_closing: false,
        });
    }

    pairs.sort_by_key(|p| (p.open_byte, p.close_byte));
    debug!(
        target: "editor_core",
        pairs = pairs.len(),
        unmatched = unmatched.len(),
        "analyzed syntax bracket pairs"
    );
    BracketAnalysis { pairs, unmatched }
}

const fn open_kind(b: u8) -> Option<BracketKind> {
    match b {
        b'(' => Some(BracketKind::Paren),
        b'[' => Some(BracketKind::Bracket),
        b'{' => Some(BracketKind::Brace),
        _ => None,
    }
}

const fn close_kind(b: u8) -> Option<BracketKind> {
    match b {
        b')' => Some(BracketKind::Paren),
        b']' => Some(BracketKind::Bracket),
        b'}' => Some(BracketKind::Brace),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::Result;
    use crate::syntax::highlight_map::HighlightSpan;

    #[test]
    fn matches_nested_brackets_and_skips_strings() -> Result<()> {
        let code = "fn foo() { let s = \"(\"; }";
        let mut hmap = HighlightMap::new();
        let str_start = code.find('"').unwrap_or(0);
        let str_end = str_start + 3;
        hmap.replace_layer(
            0,
            vec![HighlightSpan {
                start_byte: str_start,
                end_byte: str_end,
                scope: HighlightScope::String,
                priority: 1,
                layer: 0,
            }],
        )?;

        let analysis = match_brackets(code, Some(&hmap));
        assert!(analysis.unmatched.is_empty());
        assert_eq!(analysis.pairs.len(), 2);
        let brace = analysis.pair_at_cursor(code.len() - 1);
        assert_eq!(brace.map(|b| b.kind), Some(BracketKind::Brace));
        Ok(())
    }
}
