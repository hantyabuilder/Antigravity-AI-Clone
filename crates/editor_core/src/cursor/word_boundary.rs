//! Module `editor_core::cursor::word_boundary`.
//!
//! Domain responsibility: Unicode-safe word and camelCase/snake_case subword
//! boundary detection for IDE navigation (`WordLeft`, `WordRight`, `Subword`)
//! and double-click word selection.

use serde::{Deserialize, Serialize};
use tracing::debug;

/// Granularity controlling how identifiers and punctuation delimit words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WordBoundaryMode {
    /// Standard identifier word semantics (`snake_case` stays one word).
    StandardIdentifier,
    /// IDE subword navigation splitting `camelCase`, `PascalCase`, digits, and `_`.
    SubwordCamelSnake,
    /// Delimits exclusively on Unicode whitespace.
    WhitespaceOnly,
}

/// Character group assigned to each scalar value during segmentation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CharGroup {
    Whitespace,
    Underscore,
    Upper,
    Lower,
    Digit,
    Punctuation,
}

/// Char-indexed half-open span `[start_char, end_char)` identifying a word on a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordSpan {
    pub start_char: usize,
    pub end_char: usize,
    pub byte_start: usize,
    pub byte_end: usize,
}

fn classify_char(ch: char) -> CharGroup {
    if ch.is_whitespace() {
        CharGroup::Whitespace
    } else if ch == '_' {
        CharGroup::Underscore
    } else if ch.is_uppercase() {
        CharGroup::Upper
    } else if ch.is_alphabetic() {
        CharGroup::Lower
    } else if ch.is_numeric() {
        CharGroup::Digit
    } else {
        CharGroup::Punctuation
    }
}

fn is_standard_word_char(g: CharGroup) -> bool {
    matches!(
        g,
        CharGroup::Underscore | CharGroup::Upper | CharGroup::Lower | CharGroup::Digit
    )
}

/// Returns the character index of the next word boundary moving right from `char_col`.
#[must_use]
pub fn next_word_boundary(line: &str, char_col: usize, mode: WordBoundaryMode) -> usize {
    let chars: Vec<char> = line.chars().collect();
    let len = chars.len();
    if char_col >= len {
        return len;
    }

    let mut idx = char_col;
    match mode {
        WordBoundaryMode::WhitespaceOnly => {
            while idx < len && chars[idx].is_whitespace() {
                idx += 1;
            }
            while idx < len && !chars[idx].is_whitespace() {
                idx += 1;
            }
            idx
        }
        WordBoundaryMode::StandardIdentifier => {
            while idx < len && chars[idx].is_whitespace() {
                idx += 1;
            }
            if idx >= len {
                return len;
            }
            let start_is_word = is_standard_word_char(classify_char(chars[idx]));
            while idx < len {
                let g = classify_char(chars[idx]);
                if g == CharGroup::Whitespace || is_standard_word_char(g) != start_is_word {
                    break;
                }
                idx += 1;
            }
            idx
        }
        WordBoundaryMode::SubwordCamelSnake => {
            while idx < len && matches!(classify_char(chars[idx]), CharGroup::Whitespace | CharGroup::Underscore) {
                idx += 1;
            }
            if idx >= len {
                return len;
            }
            let first = classify_char(chars[idx]);
            idx += 1;
            while idx < len {
                let prev = classify_char(chars[idx - 1]);
                let cur = classify_char(chars[idx]);
                if matches!(cur, CharGroup::Whitespace | CharGroup::Underscore) {
                    break;
                }
                if first == CharGroup::Punctuation && cur != CharGroup::Punctuation {
                    break;
                }
                if first != CharGroup::Punctuation && cur == CharGroup::Punctuation {
                    break;
                }
                if prev == CharGroup::Lower && cur == CharGroup::Upper {
                    break;
                }
                if (prev == CharGroup::Digit) != (cur == CharGroup::Digit) {
                    break;
                }
                // Detect end of acronym like `HTTP` before `Server` (`HTTPServer`).
                if prev == CharGroup::Upper && cur == CharGroup::Upper {
                    if let Some(&after) = chars.get(idx + 1) {
                        if classify_char(after) == CharGroup::Lower {
                            break;
                        }
                    }
                }
                idx += 1;
            }
            idx
        }
    }
}

/// Returns the character index of the previous word boundary moving left from `char_col`.
#[must_use]
pub fn prev_word_boundary(line: &str, char_col: usize, mode: WordBoundaryMode) -> usize {
    let chars: Vec<char> = line.chars().collect();
    let mut idx = char_col.min(chars.len());
    if idx == 0 {
        return 0;
    }

    match mode {
        WordBoundaryMode::WhitespaceOnly => {
            while idx > 0 && chars[idx - 1].is_whitespace() {
                idx -= 1;
            }
            while idx > 0 && !chars[idx - 1].is_whitespace() {
                idx -= 1;
            }
            idx
        }
        WordBoundaryMode::StandardIdentifier => {
            while idx > 0 && chars[idx - 1].is_whitespace() {
                idx -= 1;
            }
            if idx == 0 {
                return 0;
            }
            let target_is_word = is_standard_word_char(classify_char(chars[idx - 1]));
            while idx > 0 {
                let g = classify_char(chars[idx - 1]);
                if g == CharGroup::Whitespace || is_standard_word_char(g) != target_is_word {
                    break;
                }
                idx -= 1;
            }
            idx
        }
        WordBoundaryMode::SubwordCamelSnake => {
            while idx > 0
                && matches!(
                    classify_char(chars[idx - 1]),
                    CharGroup::Whitespace | CharGroup::Underscore
                )
            {
                idx -= 1;
            }
            if idx == 0 {
                return 0;
            }
            let tail = classify_char(chars[idx - 1]);
            idx -= 1;
            while idx > 0 {
                let prev = classify_char(chars[idx - 1]);
                let cur = classify_char(chars[idx]);
                if matches!(prev, CharGroup::Whitespace | CharGroup::Underscore) {
                    break;
                }
                if (tail == CharGroup::Punctuation) != (prev == CharGroup::Punctuation) {
                    break;
                }
                if prev == CharGroup::Lower && cur == CharGroup::Upper {
                    break;
                }
                if (prev == CharGroup::Digit) != (cur == CharGroup::Digit) {
                    break;
                }
                if prev == CharGroup::Upper && cur == CharGroup::Upper {
                    if let Some(&next) = chars.get(idx + 1) {
                        if classify_char(next) == CharGroup::Lower {
                            break;
                        }
                    }
                }
                idx -= 1;
            }
            idx
        }
    }
}

/// Extracts all non-whitespace [`WordSpan`] slices along `line` under `mode`.
#[must_use]
pub fn segment_words(line: &str, mode: WordBoundaryMode) -> Vec<WordSpan> {
    let char_bytes: Vec<usize> = line
        .char_indices()
        .map(|(b, _)| b)
        .chain(std::iter::once(line.len()))
        .collect();
    let total_chars = char_bytes.len().saturating_sub(1);
    let mut spans = Vec::new();
    let mut pos = 0usize;

    while pos < total_chars {
        let ch = line[char_bytes[pos]..].chars().next();
        if let Some(c) = ch {
            let skip = match mode {
                WordBoundaryMode::SubwordCamelSnake => {
                    matches!(classify_char(c), CharGroup::Whitespace | CharGroup::Underscore)
                }
                _ => c.is_whitespace(),
            };
            if skip {
                pos += 1;
                continue;
            }
        }
        let end = next_word_boundary(line, pos, mode);
        if end <= pos {
            pos += 1;
            continue;
        }
        spans.push(WordSpan {
            start_char: pos,
            end_char: end,
            byte_start: char_bytes[pos],
            byte_end: char_bytes[end],
        });
        pos = end;
    }

    debug!(
        target: "editor_core",
        ?mode,
        spans = spans.len(),
        "segmented line words"
    );
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_camel_case_acronyms_and_snake_case_in_subword_mode() {
        let line = "parseHTTP2_sse_frame";
        let spans = segment_words(line, WordBoundaryMode::SubwordCamelSnake);
        let words: Vec<&str> = spans
            .iter()
            .map(|s| &line[s.byte_start..s.byte_end])
            .collect();
        assert_eq!(words, vec!["parse", "HTTP", "2", "sse", "frame"]);

        let std_spans = segment_words(line, WordBoundaryMode::StandardIdentifier);
        assert_eq!(std_spans.len(), 1);
    }

    #[test]
    fn prev_and_next_subword_boundaries_agree_on_unicode_text() {
        let line = "let αBeta_2 = 10;";
        let fwd = next_word_boundary(line, 4, WordBoundaryMode::SubwordCamelSnake);
        let subword: String = line.chars().skip(4).take(fwd - 4).collect();
        assert_eq!(fwd, 5);
        assert_eq!(subword, "α");
        let back = prev_word_boundary(line, fwd, WordBoundaryMode::SubwordCamelSnake);
        assert_eq!(back, 4);
    }
}
