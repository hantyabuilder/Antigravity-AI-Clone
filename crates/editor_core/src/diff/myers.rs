//! Module `editor_core::diff::myers`.
//!
//! Domain responsibility: pure-Rust Myers O((N+M)D) minimal line-diff algorithm,
//! hunk grouping with configurable context lines, and unified patch rendering.

use serde::{Deserialize, Serialize};
use tracing::debug;

/// Single edit operation produced by [`myers_diff`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DiffOp {
    Equal { old_line: usize, new_line: usize, text: String },
    Delete { old_line: usize, text: String },
    Insert { new_line: usize, text: String },
}

/// Contiguous unified diff hunk with surrounding context lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiffHunk {
    pub old_start: usize,
    pub old_count: usize,
    pub new_start: usize,
    pub new_count: usize,
    pub ops: Vec<DiffOp>,
}

/// Computes the minimal edit script between `old_lines` and `new_lines` using Myers' algorithm.
#[must_use]
pub fn myers_diff(old_lines: &[&str], new_lines: &[&str]) -> Vec<DiffOp> {
    let n = old_lines.len();
    let m = new_lines.len();
    let max = n + m;
    if max == 0 {
        return Vec::new();
    }

    let offset = max as isize;
    let mut v = vec![0isize; 2 * max + 1];
    let mut trace: Vec<Vec<isize>> = Vec::new();

    'outer: for d in 0..=max {
        trace.push(v.clone());
        let d_i = d as isize;
        let mut k = -d_i;
        while k <= d_i {
            let idx = (k + offset) as usize;
            let mut x = if k == -d_i || (k != d_i && v[idx - 1] < v[idx + 1]) {
                v[idx + 1]
            } else {
                v[idx - 1] + 1
            };
            let mut y = x - k;
            while (x as usize) < n
                && (y as usize) < m
                && old_lines[x as usize] == new_lines[y as usize]
            {
                x += 1;
                y += 1;
            }
            v[idx] = x;
            if (x as usize) >= n && (y as usize) >= m {
                break 'outer;
            }
            k += 2;
        }
    }

    // Backtrack from (n, m) through saved frontiers.
    let mut ops = Vec::new();
    let mut x = n as isize;
    let mut y = m as isize;

    for d in (0..trace.len()).rev() {
        let prev = &trace[d];
        let k = x - y;
        let d_i = d as isize;
        let idx = (k + offset) as usize;
        let prev_k = if d == 0 {
            0
        } else if k == -d_i || (k != d_i && prev[idx - 1] < prev[idx + 1]) {
            k + 1
        } else {
            k - 1
        };
        let prev_x = if d == 0 {
            0
        } else {
            prev[(prev_k + offset) as usize]
        };
        let prev_y = prev_x - prev_k;

        while x > prev_x && y > prev_y {
            x -= 1;
            y -= 1;
            ops.push(DiffOp::Equal {
                old_line: x as usize,
                new_line: y as usize,
                text: old_lines[x as usize].to_owned(),
            });
        }
        if d > 0 {
            if x == prev_x {
                y -= 1;
                ops.push(DiffOp::Insert {
                    new_line: y as usize,
                    text: new_lines[y as usize].to_owned(),
                });
            } else {
                x -= 1;
                ops.push(DiffOp::Delete {
                    old_line: x as usize,
                    text: old_lines[x as usize].to_owned(),
                });
            }
        }
    }

    ops.reverse();
    debug!(
        target: "editor_core",
        old_len = n,
        new_len = m,
        ops = ops.len(),
        "computed Myers diff"
    );
    ops
}

/// Groups a flat edit script into unified hunks with `context` equal lines on each side.
#[must_use]
pub fn group_hunks(ops: &[DiffOp], context: usize) -> Vec<DiffHunk> {
    let changed_indices: Vec<usize> = ops
        .iter()
        .enumerate()
        .filter(|(_, op)| !matches!(op, DiffOp::Equal { .. }))
        .map(|(i, _)| i)
        .collect();
    if changed_indices.is_empty() {
        return Vec::new();
    }

    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for idx in changed_indices {
        let start = idx.saturating_sub(context);
        let end = (idx + context + 1).min(ops.len());
        if let Some(last) = ranges.last_mut() {
            if start <= last.1 {
                last.1 = last.1.max(end);
                continue;
            }
        }
        ranges.push((start, end));
    }

    let mut hunks = Vec::with_capacity(ranges.len());
    for (start, end) in ranges {
        let slice = &ops[start..end];
        let mut old_start = None;
        let mut new_start = None;
        let mut old_count = 0usize;
        let mut new_count = 0usize;
        for op in slice {
            match op {
                DiffOp::Equal { old_line, new_line, .. } => {
                    if old_start.is_none() {
                        old_start = Some(*old_line + 1);
                    }
                    if new_start.is_none() {
                        new_start = Some(*new_line + 1);
                    }
                    old_count += 1;
                    new_count += 1;
                }
                DiffOp::Delete { old_line, .. } => {
                    if old_start.is_none() {
                        old_start = Some(*old_line + 1);
                    }
                    old_count += 1;
                }
                DiffOp::Insert { new_line, .. } => {
                    if new_start.is_none() {
                        new_start = Some(*new_line + 1);
                    }
                    new_count += 1;
                }
            }
        }
        hunks.push(DiffHunk {
            old_start: old_start.unwrap_or(1),
            old_count,
            new_start: new_start.unwrap_or(1),
            new_count,
            ops: slice.to_vec(),
        });
    }
    hunks
}

/// Renders a standard unified diff patch comparing `old_text` and `new_text`.
#[must_use]
pub fn render_unified_diff(
    old_label: &str,
    new_label: &str,
    old_text: &str,
    new_text: &str,
    context: usize,
) -> String {
    let old_lines: Vec<&str> = old_text.lines().collect();
    let new_lines: Vec<&str> = new_text.lines().collect();
    let ops = myers_diff(&old_lines, &new_lines);
    let hunks = group_hunks(&ops, context);
    if hunks.is_empty() {
        return String::new();
    }

    let mut out = format!("--- {old_label}\n+++ {new_label}\n");
    for hunk in hunks {
        out.push_str(&format!(
            "@@ -{},{} +{},{} @@\n",
            hunk.old_start, hunk.old_count, hunk.new_start, hunk.new_count
        ));
        for op in hunk.ops {
            match op {
                DiffOp::Equal { text, .. } => {
                    out.push(' ');
                    out.push_str(&text);
                    out.push('\n');
                }
                DiffOp::Delete { text, .. } => {
                    out.push('-');
                    out.push_str(&text);
                    out.push('\n');
                }
                DiffOp::Insert { text, .. } => {
                    out.push('+');
                    out.push_str(&text);
                    out.push('\n');
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_minimal_edit_script_and_unified_patch() {
        let old = "a\nb\nc\nd\n";
        let new = "a\nb\nx\ny\nd\n";
        let patch = render_unified_diff("a.rs", "b.rs", old, new, 1);
        assert!(patch.contains("--- a.rs"));
        assert!(patch.contains("+++ b.rs"));
        assert!(patch.contains("-c"));
        assert!(patch.contains("+x"));
        assert!(patch.contains("+y"));
    }

    #[test]
    fn identical_inputs_produce_empty_patch() {
        let text = "line1\nline2\n";
        assert!(render_unified_diff("a", "b", text, text, 3).is_empty());
    }
}
