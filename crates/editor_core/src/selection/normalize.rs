//! Module `editor_core::selection::normalize`.
//!
//! Domain responsibility: multi-cursor selection normalization ensuring valid UTF-8
//! character boundaries, clamping against buffer length, deduplicating identical
//! carets, and merging overlapping ranges while preserving primary-selection identity.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::selection::range_ops::{ByteSpan, snap_span_to_char_boundaries};

/// Directional selection storing signed anchor and active head offsets plus stable ID.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectedSelection {
    pub id: u64,
    pub anchor: usize,
    pub head: usize,
    pub is_primary: bool,
}

impl DirectedSelection {
    /// Returns the ordered `[start, end)` span regardless of selection direction.
    #[must_use]
    pub fn span(self) -> ByteSpan {
        ByteSpan::new(self.anchor, self.head)
    }

    /// Returns `true` when anchor and head coincide (zero-width caret).
    #[must_use]
    pub fn is_caret(self) -> bool {
        self.anchor == self.head
    }

    /// Returns `true` when the head precedes the anchor in the buffer.
    #[must_use]
    pub fn is_reversed(self) -> bool {
        self.head < self.anchor
    }
}

/// Normalizes a collection of multi-cursor selections against `text`:
/// 1. Snaps every anchor/head to UTF-8 boundaries within `0..=text.len()`.
/// 2. Sorts by `(span.start, span.end, id)`.
/// 3. Merges overlapping ranges (or coincident carets) while keeping primary flag if any merged member was primary.
#[must_use]
pub fn normalize_selections(text: &str, selections: Vec<DirectedSelection>) -> Vec<DirectedSelection> {
    if selections.is_empty() {
        return selections;
    }

    let mut snapped: Vec<DirectedSelection> = selections
        .into_iter()
        .map(|sel| {
            let reversed = sel.is_reversed();
            let bound = snap_span_to_char_boundaries(text, sel.span());
            if reversed {
                DirectedSelection {
                    id: sel.id,
                    anchor: bound.end,
                    head: bound.start,
                    is_primary: sel.is_primary,
                }
            } else {
                DirectedSelection {
                    id: sel.id,
                    anchor: bound.start,
                    head: bound.end,
                    is_primary: sel.is_primary,
                }
            }
        })
        .collect();

    snapped.sort_by_key(|s| (s.span().start, s.span().end, !s.is_primary, s.id));

    let mut merged: Vec<DirectedSelection> = Vec::with_capacity(snapped.len());
    for current in snapped {
        if let Some(prev) = merged.last_mut() {
            let prev_span = prev.span();
            let cur_span = current.span();
            let should_merge = if prev_span.is_empty() && cur_span.is_empty() {
                prev_span.start == cur_span.start
            } else if prev_span.is_empty() || cur_span.is_empty() {
                let pt = if prev_span.is_empty() { prev_span.start } else { cur_span.start };
                let range = if prev_span.is_empty() { cur_span } else { prev_span };
                pt >= range.start && pt <= range.end
            } else {
                prev_span.start < cur_span.end && cur_span.start < prev_span.end
            };

            if should_merge {
                let union_start = prev_span.start.min(cur_span.start);
                let union_end = prev_span.end.max(cur_span.end);
                let reversed = if current.is_primary && !prev.is_primary {
                    current.is_reversed()
                } else {
                    prev.is_reversed()
                };
                prev.is_primary = prev.is_primary || current.is_primary;
                if current.is_primary {
                    prev.id = current.id;
                }
                if reversed {
                    prev.anchor = union_end;
                    prev.head = union_start;
                } else {
                    prev.anchor = union_start;
                    prev.head = union_end;
                }
                continue;
            }
        }
        merged.push(current);
    }

    ensure_single_primary(&mut merged);
    debug!(
        target: "editor_core",
        count = merged.len(),
        "normalized multi-cursor selections"
    );
    merged
}

fn ensure_single_primary(selections: &mut [DirectedSelection]) {
    let mut seen_primary = false;
    for sel in selections.iter_mut() {
        if sel.is_primary {
            if seen_primary {
                sel.is_primary = false;
            } else {
                seen_primary = true;
            }
        }
    }
    if !seen_primary {
        if let Some(first) = selections.first_mut() {
            first.is_primary = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snaps_utf8_and_coalesces_overlapping_selections() {
        let text = "a😀bcd\nef";
        let out = normalize_selections(
            text,
            vec![
                DirectedSelection {
                    id: 1,
                    anchor: 2,
                    head: 7,
                    is_primary: false,
                },
                DirectedSelection {
                    id: 2,
                    anchor: 8,
                    head: 6,
                    is_primary: true,
                },
                DirectedSelection {
                    id: 3,
                    anchor: 999,
                    head: 999,
                    is_primary: false,
                },
            ],
        );
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].id, 2);
        assert!(out[0].is_primary);
        assert!(out[0].is_reversed());
        assert_eq!(out[0].span(), ByteSpan::new(1, 8));
        assert_eq!(out[1].span(), ByteSpan::new(text.len(), text.len()));
    }
}
