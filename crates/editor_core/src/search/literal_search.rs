//! Fast literal text search and replace supporting case folding, whole-word guards, and `rayon` scanning.

use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{EditorCoreError, Result};

/// Matching configuration applied during literal buffer search.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchOptions {
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub max_results: usize,
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            case_sensitive: true,
            whole_word: false,
            max_results: 5_000,
        }
    }
}

/// Exact byte-range and line/column coordinate of a literal search hit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LiteralMatch {
    pub byte_start: usize,
    pub byte_end: usize,
    /// 0-based line index where the match begins.
    pub line: usize,
    /// 0-based UTF-8 byte offset within the line.
    pub col: usize,
    pub line_preview: String,
}

/// Output produced by [`replace_all_literal`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReplaceResult {
    pub text: String,
    pub replaced_count: usize,
}

/// Performs single-threaded literal search with UTF-8-safe case folding and whole-word checks.
pub fn find_all_literal(
    haystack: &str,
    needle: &str,
    options: SearchOptions,
) -> Result<Vec<LiteralMatch>> {
    validate_query(needle, options)?;
    let mut matches = Vec::new();
    let mut line_start = 0usize;

    for (line_idx, raw_line) in haystack.split('\n').enumerate() {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        scan_line(line, line_idx, line_start, needle, options, &mut matches);
        if matches.len() >= options.max_results {
            matches.truncate(options.max_results);
            break;
        }
        line_start = line_start.saturating_add(raw_line.len()).saturating_add(1);
    }

    debug!(
        target: "editor_core",
        hits = matches.len(),
        case_sensitive = options.case_sensitive,
        whole_word = options.whole_word,
        "completed literal search"
    );
    Ok(matches)
}

/// Performs parallel multi-line literal search using `rayon`, preserving document order.
pub fn find_all_literal_parallel(
    haystack: &str,
    needle: &str,
    options: SearchOptions,
) -> Result<Vec<LiteralMatch>> {
    validate_query(needle, options)?;
    let mut lines: Vec<(usize, usize, &str)> = Vec::new();
    let mut offset = 0usize;
    for (idx, raw) in haystack.split('\n').enumerate() {
        let trimmed = raw.strip_suffix('\r').unwrap_or(raw);
        lines.push((idx, offset, trimmed));
        offset = offset.saturating_add(raw.len()).saturating_add(1);
    }

    let per_line: Vec<Vec<LiteralMatch>> = lines
        .par_iter()
        .map(|&(line_idx, line_start, line)| {
            let mut local = Vec::new();
            scan_line(line, line_idx, line_start, needle, options, &mut local);
            local
        })
        .collect();

    let mut out = Vec::new();
    for mut bucket in per_line {
        let remaining = options.max_results.saturating_sub(out.len());
        if remaining == 0 {
            break;
        }
        if bucket.len() > remaining {
            bucket.truncate(remaining);
        }
        out.extend(bucket);
    }
    Ok(out)
}

/// Replaces every non-overlapping match of `needle` with `replacement`.
pub fn replace_all_literal(
    haystack: &str,
    needle: &str,
    replacement: &str,
    options: SearchOptions,
) -> Result<ReplaceResult> {
    let matches = find_all_literal(haystack, needle, options)?;
    if matches.is_empty() {
        return Ok(ReplaceResult {
            text: haystack.to_owned(),
            replaced_count: 0,
        });
    }

    let mut out = String::with_capacity(haystack.len());
    let mut cursor = 0usize;
    for hit in &matches {
        if hit.byte_start >= cursor && hit.byte_end <= haystack.len() {
            out.push_str(&haystack[cursor..hit.byte_start]);
            out.push_str(replacement);
            cursor = hit.byte_end;
        }
    }
    out.push_str(&haystack[cursor..]);

    Ok(ReplaceResult {
        text: out,
        replaced_count: matches.len(),
    })
}

fn validate_query(needle: &str, options: SearchOptions) -> Result<()> {
    if needle.is_empty() {
        return Err(EditorCoreError::InvalidState(
            "search needle cannot be empty".to_owned(),
        ));
    }
    if options.max_results == 0 {
        return Err(EditorCoreError::InvalidState(
            "search max_results must be greater than zero".to_owned(),
        ));
    }
    Ok(())
}

fn scan_line(
    line: &str,
    line_idx: usize,
    line_start: usize,
    needle: &str,
    options: SearchOptions,
    out: &mut Vec<LiteralMatch>,
) {
    if options.case_sensitive {
        let mut search_from = 0usize;
        while let Some(rel) = line[search_from..].find(needle) {
            let col = search_from.saturating_add(rel);
            let end = col.saturating_add(needle.len());
            if !options.whole_word || is_whole_word(line, col, end) {
                out.push(LiteralMatch {
                    byte_start: line_start.saturating_add(col),
                    byte_end: line_start.saturating_add(end),
                    line: line_idx,
                    col,
                    line_preview: line.to_owned(),
                });
                if out.len() >= options.max_results {
                    return;
                }
            }
            search_from = end;
        }
        return;
    }

    // Unicode-safe case-insensitive match via character offset mapping.
    let needle_lower: Vec<char> = needle.chars().flat_map(char::to_lowercase).collect();
    if needle_lower.is_empty() {
        return;
    }
    let mut folded: Vec<(char, usize, usize)> = Vec::with_capacity(line.len());
    for (byte_pos, ch) in line.char_indices() {
        let byte_end = byte_pos.saturating_add(ch.len_utf8());
        for lower in ch.to_lowercase() {
            folded.push((lower, byte_pos, byte_end));
        }
    }

    let n_len = needle_lower.len();
    let mut i = 0usize;
    while i + n_len <= folded.len() {
        let matched = folded[i..i + n_len]
            .iter()
            .zip(needle_lower.iter())
            .all(|((a, _, _), b)| a == b);
        if matched {
            let col = folded[i].1;
            let end = folded[i + n_len - 1].2;
            if !options.whole_word || is_whole_word(line, col, end) {
                out.push(LiteralMatch {
                    byte_start: line_start.saturating_add(col),
                    byte_end: line_start.saturating_add(end),
                    line: line_idx,
                    col,
                    line_preview: line.to_owned(),
                });
                if out.len() >= options.max_results {
                    return;
                }
                i += n_len;
                continue;
            }
        }
        i += 1;
    }
}

fn is_whole_word(line: &str, byte_start: usize, byte_end: usize) -> bool {
    let prev_is_word = line[..byte_start]
        .chars()
        .next_back()
        .is_some_and(is_word_char);
    let next_is_word = line[byte_end..]
        .chars()
        .next()
        .is_some_and(is_word_char);
    !prev_is_word && !next_is_word
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_case_insensitive_whole_word_and_parallel_search() -> Result<()> {
        let text = "RopeBuffer rope rope_buf\nROPE buffer\n";
        let opts = SearchOptions {
            case_sensitive: false,
            whole_word: true,
            max_results: 16,
        };
        let seq = find_all_literal(text, "rope", opts)?;
        let par = find_all_literal_parallel(text, "rope", opts)?;
        assert_eq!(seq, par);
        assert_eq!(seq.len(), 2);
        assert_eq!(seq[0].line, 0);
        assert_eq!(seq[1].line, 1);

        let replaced = replace_all_literal(text, "rope", "BTree", opts)?;
        assert_eq!(replaced.replaced_count, 2);
        assert_eq!(replaced.text, "RopeBuffer BTree rope_buf\nBTree buffer\n");
        Ok(())
    }
}
