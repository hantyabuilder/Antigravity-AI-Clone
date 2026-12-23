//! Histogram diff algorithm producing structured hunks and unified patches.

use std::collections::HashMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

/// Classification of a single line inside a computed diff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiffLineKind {
    Context,
    Added,
    Removed,
}

/// Single line entry produced by [`HistogramDiff`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub old_line: Option<usize>,
    pub new_line: Option<usize>,
    pub text: String,
}

/// Contiguous changed region including surrounding context lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffHunk {
    pub old_start: usize,
    pub old_len: usize,
    pub new_start: usize,
    pub new_len: usize,
    pub lines: Vec<DiffLine>,
}

/// Summary counts describing additions and deletions across a diff.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct DiffStats {
    pub added: usize,
    pub removed: usize,
    pub unchanged: usize,
}

/// Complete line diff output ready for inline display or unified patch export.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistogramDiff {
    pub lines: Vec<DiffLine>,
    pub hunks: Vec<DiffHunk>,
    pub stats: DiffStats,
}

impl HistogramDiff {
    /// Computes a histogram diff between `old_text` and `new_text` with `context_lines`.
    #[must_use]
    pub fn compute(old_text: &str, new_text: &str, context_lines: usize) -> Self {
        let old_lines = split_lines(old_text);
        let new_lines = split_lines(new_text);

        let mut pairs: Vec<(usize, usize)> = Vec::new();
        histogram_match(&old_lines, &new_lines, 0, old_lines.len(), 0, new_lines.len(), &mut pairs);

        let mut lines = Vec::with_capacity(old_lines.len() + new_lines.len());
        let mut stats = DiffStats::default();
        let mut old_cursor = 0usize;
        let mut new_cursor = 0usize;

        for (match_old, match_new) in pairs {
            while old_cursor < match_old {
                lines.push(DiffLine {
                    kind: DiffLineKind::Removed,
                    old_line: Some(old_cursor + 1),
                    new_line: None,
                    text: old_lines[old_cursor].to_owned(),
                });
                stats.removed = stats.removed.saturating_add(1);
                old_cursor = old_cursor.saturating_add(1);
            }
            while new_cursor < match_new {
                lines.push(DiffLine {
                    kind: DiffLineKind::Added,
                    old_line: None,
                    new_line: Some(new_cursor + 1),
                    text: new_lines[new_cursor].to_owned(),
                });
                stats.added = stats.added.saturating_add(1);
                new_cursor = new_cursor.saturating_add(1);
            }
            lines.push(DiffLine {
                kind: DiffLineKind::Context,
                old_line: Some(match_old + 1),
                new_line: Some(match_new + 1),
                text: old_lines[match_old].to_owned(),
            });
            stats.unchanged = stats.unchanged.saturating_add(1);
            old_cursor = match_old.saturating_add(1);
            new_cursor = match_new.saturating_add(1);
        }

        while old_cursor < old_lines.len() {
            lines.push(DiffLine {
                kind: DiffLineKind::Removed,
                old_line: Some(old_cursor + 1),
                new_line: None,
                text: old_lines[old_cursor].to_owned(),
            });
            stats.removed = stats.removed.saturating_add(1);
            old_cursor = old_cursor.saturating_add(1);
        }
        while new_cursor < new_lines.len() {
            lines.push(DiffLine {
                kind: DiffLineKind::Added,
                old_line: None,
                new_line: Some(new_cursor + 1),
                text: new_lines[new_cursor].to_owned(),
            });
            stats.added = stats.added.saturating_add(1);
            new_cursor = new_cursor.saturating_add(1);
        }

        let hunks = build_hunks(&lines, context_lines);
        Self {
            lines,
            hunks,
            stats,
        }
    }

    /// Formats all hunks into standard unified diff syntax (`--- a/...`, `+++ b/...`).
    #[must_use]
    pub fn to_unified_patch(&self, old_path: &str, new_path: &str) -> String {
        if self.hunks.is_empty() {
            return String::new();
        }
        let mut out = String::new();
        let _ = writeln!(out, "--- a/{old_path}");
        let _ = writeln!(out, "+++ b/{new_path}");
        for hunk in &self.hunks {
            let _ = writeln!(
                out,
                "@@ -{},{} +{},{} @@",
                hunk.old_start, hunk.old_len, hunk.new_start, hunk.new_len
            );
            for line in &hunk.lines {
                let prefix = match line.kind {
                    DiffLineKind::Context => ' ',
                    DiffLineKind::Added => '+',
                    DiffLineKind::Removed => '-',
                };
                let _ = writeln!(out, "{prefix}{}", line.text);
            }
        }
        out
    }
}

fn split_lines(text: &str) -> Vec<&str> {
    if text.is_empty() {
        Vec::new()
    } else {
        text.lines().collect()
    }
}

fn histogram_match(
    old_lines: &[&str],
    new_lines: &[&str],
    mut old_start: usize,
    mut old_end: usize,
    mut new_start: usize,
    mut new_end: usize,
    out_matches: &mut Vec<(usize, usize)>,
) {
    // 1. Trim identical leading prefix.
    while old_start < old_end && new_start < new_end && old_lines[old_start] == new_lines[new_start] {
        out_matches.push((old_start, new_start));
        old_start = old_start.saturating_add(1);
        new_start = new_start.saturating_add(1);
    }

    // 2. Collect identical trailing suffix to emit after recursion.
    let mut suffix = Vec::new();
    while old_end > old_start && new_end > new_start && old_lines[old_end - 1] == new_lines[new_end - 1] {
        old_end = old_end.saturating_sub(1);
        new_end = new_end.saturating_sub(1);
        suffix.push((old_end, new_end));
    }

    if old_start < old_end && new_start < new_end {
        if let Some((best_old, best_new, best_len)) =
            find_lowest_occurrence_anchor(old_lines, new_lines, old_start, old_end, new_start, new_end)
        {
            histogram_match(old_lines, new_lines, old_start, best_old, new_start, best_new, out_matches);
            for offset in 0..best_len {
                out_matches.push((best_old + offset, best_new + offset));
            }
            histogram_match(
                old_lines,
                new_lines,
                best_old + best_len,
                old_end,
                best_new + best_len,
                new_end,
                out_matches,
            );
        }
    }

    suffix.reverse();
    out_matches.extend(suffix);
}

fn find_lowest_occurrence_anchor(
    old_lines: &[&str],
    new_lines: &[&str],
    old_start: usize,
    old_end: usize,
    new_start: usize,
    new_end: usize,
) -> Option<(usize, usize, usize)> {
    let mut old_positions: HashMap<&str, Vec<usize>> = HashMap::new();
    for (idx, line) in old_lines[old_start..old_end].iter().enumerate() {
        old_positions.entry(*line).or_default().push(old_start + idx);
    }

    let mut best_freq = usize::MAX;
    let mut best_match: Option<(usize, usize, usize)> = None;

    for (new_rel, line) in new_lines[new_start..new_end].iter().enumerate() {
        let Some(positions) = old_positions.get(*line) else {
            continue;
        };
        let freq = positions.len();
        if freq > best_freq {
            continue;
        }
        let new_idx = new_start + new_rel;
        for &old_idx in positions {
            let mut len = 1usize;
            while old_idx + len < old_end
                && new_idx + len < new_end
                && old_lines[old_idx + len] == new_lines[new_idx + len]
            {
                len = len.saturating_add(1);
            }
            let replace = freq < best_freq
                || best_match.is_none_or(|(_, _, prev_len)| len > prev_len);
            if replace {
                best_freq = freq;
                best_match = Some((old_idx, new_idx, len));
            }
        }
    }

    best_match
}

fn build_hunks(lines: &[DiffLine], context: usize) -> Vec<DiffHunk> {
    let changed_indices: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter_map(|(idx, line)| (line.kind != DiffLineKind::Context).then_some(idx))
        .collect();

    if changed_indices.is_empty() {
        return Vec::new();
    }

    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for idx in changed_indices {
        let start = idx.saturating_sub(context);
        let end = idx.saturating_add(context + 1).min(lines.len());
        if let Some(last) = ranges.last_mut() {
            if start <= last.1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        ranges.push((start, end));
    }

    ranges
        .into_iter()
        .map(|(start, end)| {
            let slice = lines[start..end].to_vec();
            let old_start = slice.iter().find_map(|l| l.old_line).unwrap_or(1);
            let new_start = slice.iter().find_map(|l| l.new_line).unwrap_or(1);
            let old_len = slice.iter().filter(|l| l.old_line.is_some()).count();
            let new_len = slice.iter().filter(|l| l.new_line.is_some()).count();
            DiffHunk {
                old_start,
                old_len,
                new_start,
                new_len,
                lines: slice,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_unified_patch_with_histogram_anchors() {
        let old = "fn main() {\n    let a = 1;\n    let b = 2;\n}\n";
        let new = "fn main() {\n    let a = 1;\n    let b = 42;\n    let c = 3;\n}\n";
        let diff = HistogramDiff::compute(old, new, 1);
        assert_eq!(diff.stats.removed, 1);
        assert_eq!(diff.stats.added, 2);
        let patch = diff.to_unified_patch("src/main.rs", "src/main.rs");
        assert!(patch.contains("@@ "));
        assert!(patch.contains("-    let b = 2;"));
        assert!(patch.contains("+    let b = 42;"));
    }
}
