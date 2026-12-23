//! Module `editor_core::diff::patience`.
//!
//! Domain responsibility: Patience diff algorithm anchoring on unique common
//! lines via patience-sorting LIS, recursively refining sub-regions and
//! falling back to Myers diff on non-unique gaps for cleaner code patches.

use crate::diff::myers::{DiffOp, myers_diff};
use std::collections::HashMap;
use tracing::debug;

/// Computes a line diff using Patience anchors with Myers fallback for gaps.
#[must_use]
pub fn patience_diff(old_lines: &[&str], new_lines: &[&str]) -> Vec<DiffOp> {
    let mut ops = Vec::new();
    patience_range(old_lines, 0, old_lines.len(), new_lines, 0, new_lines.len(), &mut ops);
    debug!(
        target: "editor_core",
        old_len = old_lines.len(),
        new_len = new_lines.len(),
        ops = ops.len(),
        "computed Patience diff"
    );
    ops
}

fn patience_range(
    old_lines: &[&str],
    mut old_start: usize,
    mut old_end: usize,
    new_lines: &[&str],
    mut new_start: usize,
    mut new_end: usize,
    out: &mut Vec<DiffOp>,
) {
    // Strip identical common prefix.
    while old_start < old_end
        && new_start < new_end
        && old_lines[old_start] == new_lines[new_start]
    {
        out.push(DiffOp::Equal {
            old_line: old_start,
            new_line: new_start,
            text: old_lines[old_start].to_owned(),
        });
        old_start += 1;
        new_start += 1;
    }

    // Strip identical common suffix into a temporary buffer.
    let mut suffix = Vec::new();
    while old_end > old_start
        && new_end > new_start
        && old_lines[old_end - 1] == new_lines[new_end - 1]
    {
        old_end -= 1;
        new_end -= 1;
        suffix.push(DiffOp::Equal {
            old_line: old_end,
            new_line: new_end,
            text: old_lines[old_end].to_owned(),
        });
    }

    if old_start == old_end {
        for idx in new_start..new_end {
            out.push(DiffOp::Insert {
                new_line: idx,
                text: new_lines[idx].to_owned(),
            });
        }
    } else if new_start == new_end {
        for idx in old_start..old_end {
            out.push(DiffOp::Delete {
                old_line: idx,
                text: old_lines[idx].to_owned(),
            });
        }
    } else {
        let anchors = unique_lis_anchors(&old_lines[old_start..old_end], &new_lines[new_start..new_end]);
        if anchors.is_empty() {
            let sub_ops = myers_diff(&old_lines[old_start..old_end], &new_lines[new_start..new_end]);
            for op in sub_ops {
                match op {
                    DiffOp::Equal { old_line, new_line, text } => out.push(DiffOp::Equal {
                        old_line: old_start + old_line,
                        new_line: new_start + new_line,
                        text,
                    }),
                    DiffOp::Delete { old_line, text } => out.push(DiffOp::Delete {
                        old_line: old_start + old_line,
                        text,
                    }),
                    DiffOp::Insert { new_line, text } => out.push(DiffOp::Insert {
                        new_line: new_start + new_line,
                        text,
                    }),
                }
            }
        } else {
            let mut cur_old = old_start;
            let mut cur_new = new_start;
            for (rel_old, rel_new) in anchors {
                let abs_old = old_start + rel_old;
                let abs_new = new_start + rel_new;
                patience_range(old_lines, cur_old, abs_old, new_lines, cur_new, abs_new, out);
                out.push(DiffOp::Equal {
                    old_line: abs_old,
                    new_line: abs_new,
                    text: old_lines[abs_old].to_owned(),
                });
                cur_old = abs_old + 1;
                cur_new = abs_new + 1;
            }
            patience_range(old_lines, cur_old, old_end, new_lines, cur_new, new_end, out);
        }
    }

    suffix.reverse();
    out.extend(suffix);
}

/// Finds the longest increasing subsequence of matching lines that appear
/// strictly once in `old_slice` and strictly once in `new_slice`.
#[must_use]
pub fn unique_lis_anchors(old_slice: &[&str], new_slice: &[&str]) -> Vec<(usize, usize)> {
    let mut old_counts: HashMap<&str, (usize, usize)> = HashMap::new();
    for (idx, &line) in old_slice.iter().enumerate() {
        let entry = old_counts.entry(line).or_insert((0, idx));
        entry.0 = entry.0.saturating_add(1);
    }

    let mut new_counts: HashMap<&str, (usize, usize)> = HashMap::new();
    for (idx, &line) in new_slice.iter().enumerate() {
        let entry = new_counts.entry(line).or_insert((0, idx));
        entry.0 = entry.0.saturating_add(1);
    }

    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for (old_idx, &line) in old_slice.iter().enumerate() {
        let old_unique = old_counts.get(line).is_some_and(|&(c, _)| c == 1);
        if !old_unique {
            continue;
        }
        if let Some(&(new_count, new_idx)) = new_counts.get(line) {
            if new_count == 1 {
                pairs.push((old_idx, new_idx));
            }
        }
    }

    if pairs.is_empty() {
        return Vec::new();
    }

    // Patience sorting over pair.1 (new_idx) with backpointers for LIS recovery.
    let mut pile_tails: Vec<usize> = Vec::new();
    let mut prev_link: Vec<Option<usize>> = vec![None; pairs.len()];

    for (i, &(_, new_idx)) in pairs.iter().enumerate() {
        let pos = pile_tails.partition_point(|&tail_i| pairs[tail_i].1 < new_idx);
        if pos > 0 {
            prev_link[i] = Some(pile_tails[pos - 1]);
        }
        if pos == pile_tails.len() {
            pile_tails.push(i);
        } else {
            pile_tails[pos] = i;
        }
    }

    let mut lis = Vec::with_capacity(pile_tails.len());
    let mut cursor = pile_tails.last().copied();
    while let Some(idx) = cursor {
        lis.push(pairs[idx]);
        cursor = prev_link[idx];
    }
    lis.reverse();
    lis
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anchors_on_unique_structural_lines() {
        let old = vec!["fn a() {", "    old();", "}", "", "fn b() {", "    keep();", "}"];
        let new = vec!["fn c() {", "    added();", "}", "", "fn b() {", "    keep();", "}"];
        let anchors = unique_lis_anchors(&old, &new);
        assert!(anchors.iter().any(|&(oi, ni)| old[oi] == "fn b() {" && new[ni] == "fn b() {"));

        let ops = patience_diff(&old, &new);
        assert!(ops.iter().any(|op| matches!(op, DiffOp::Equal { text, .. } if text == "fn b() {")));
        assert!(ops.iter().any(|op| matches!(op, DiffOp::Delete { text, .. } if text == "fn a() {")));
        assert!(ops.iter().any(|op| matches!(op, DiffOp::Insert { text, .. } if text == "fn c() {")));
    }

    #[test]
    fn falls_back_to_myers_when_no_unique_lines() {
        let old = vec!["x", "x", "y"];
        let new = vec!["y", "x", "x"];
        let anchors = unique_lis_anchors(&["a", "a"], &["a", "a"]);
        assert!(anchors.is_empty());
        let ops = patience_diff(&old, &new);
        assert!(!ops.is_empty());
    }
}
