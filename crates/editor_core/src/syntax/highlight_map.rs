//! Layered syntax highlight span map merging grammar, injection, and semantic token ranges.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{EditorCoreError, Result};

/// Canonical syntax token classification decoupled from theme color tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum HighlightScope {
    Comment,
    Keyword,
    Type,
    Function,
    String,
    Number,
    Operator,
    Attribute,
    Identifier,
    Constant,
}

/// Single highlighted byte range tagged with layer priority for conflict resolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HighlightSpan {
    pub start_byte: usize,
    pub end_byte: usize,
    pub scope: HighlightScope,
    /// Higher priority wins when two spans overlap (e.g. semantic tokens over syntax captures).
    pub priority: u16,
    /// Injection layer depth (0 for host language, >0 for embedded languages).
    pub layer: u8,
}

impl HighlightSpan {
    /// Returns `true` if this span overlaps `[range_start, range_end)`.
    #[must_use]
    pub fn overlaps(&self, range_start: usize, range_end: usize) -> bool {
        self.start_byte < range_end && range_start < self.end_byte
    }
}

/// Flattened, priority-resolved span store supporting incremental edit shifting and viewport queries.
#[derive(Debug, Clone, Default)]
pub struct HighlightMap {
    spans: Vec<HighlightSpan>,
}

impl HighlightMap {
    /// Creates an empty [`HighlightMap`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Replaces all spans belonging to `layer` and re-sorts the map deterministically.
    pub fn replace_layer(&mut self, layer: u8, incoming: Vec<HighlightSpan>) -> Result<()> {
        for span in &incoming {
            if span.end_byte <= span.start_byte {
                return Err(EditorCoreError::InvalidState(format!(
                    "highlight span end_byte ({}) must exceed start_byte ({})",
                    span.end_byte, span.start_byte
                )));
            }
        }
        self.spans.retain(|s| s.layer != layer);
        self.spans.extend(incoming);
        self.spans.sort_by_key(|s| (s.start_byte, s.end_byte, s.priority, s.layer));
        debug!(
            target: "editor_core",
            layer,
            total_spans = self.spans.len(),
            "replaced syntax highlight layer"
        );
        Ok(())
    }

    /// Resolves non-overlapping highlighted segments strictly inside `[range_start, range_end)`.
    #[must_use]
    pub fn resolve_range(&self, range_start: usize, range_end: usize) -> Vec<HighlightSpan> {
        if range_end <= range_start {
            return Vec::new();
        }
        let active: Vec<&HighlightSpan> = self
            .spans
            .iter()
            .filter(|s| s.overlaps(range_start, range_end))
            .collect();
        if active.is_empty() {
            return Vec::new();
        }

        // Sweep-line boundary partition picking the highest (priority, layer) winner per slice.
        let mut points: Vec<usize> = Vec::with_capacity(active.len() * 2 + 2);
        points.push(range_start);
        points.push(range_end);
        for span in &active {
            points.push(span.start_byte.max(range_start));
            points.push(span.end_byte.min(range_end));
        }
        points.sort_unstable();
        points.dedup();

        let mut out: Vec<HighlightSpan> = Vec::new();
        for pair in points.windows(2) {
            let seg_s = pair[0];
            let seg_e = pair[1];
            if seg_e <= seg_s {
                continue;
            }
            let winner = active
                .iter()
                .filter(|s| s.start_byte <= seg_s && s.end_byte >= seg_e)
                .max_by_key(|s| (s.priority, s.layer));
            if let Some(span) = winner {
                if let Some(prev) = out.last_mut() {
                    if prev.end_byte == seg_s && prev.scope == span.scope && prev.layer == span.layer {
                        prev.end_byte = seg_e;
                        continue;
                    }
                }
                out.push(HighlightSpan {
                    start_byte: seg_s,
                    end_byte: seg_e,
                    scope: span.scope,
                    priority: span.priority,
                    layer: span.layer,
                });
            }
        }
        out
    }

    /// Shifts highlight byte offsets in place after an edit before tree-sitter reparsing finishes.
    pub fn shift_for_edit(&mut self, edit_start: usize, removed_len: usize, inserted_len: usize) {
        let edit_end = edit_start.saturating_add(removed_len);
        let new_end = edit_start.saturating_add(inserted_len);

        let mut kept = Vec::with_capacity(self.spans.len());
        for mut span in self.spans.drain(..) {
            if span.end_byte <= edit_start {
                kept.push(span);
            } else if span.start_byte >= edit_end {
                let delta_from_end = span.start_byte.saturating_sub(edit_end);
                let len = span.end_byte.saturating_sub(span.start_byte);
                span.start_byte = new_end.saturating_add(delta_from_end);
                span.end_byte = span.start_byte.saturating_add(len);
                kept.push(span);
            }
        }
        self.spans = kept;
    }

    /// Total stored highlight spans across all layers.
    #[must_use]
    pub fn len(&self) -> usize {
        self.spans.len()
    }

    /// Returns `true` when no spans are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.spans.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_overlapping_priorities_and_shifts_edits() -> Result<()> {
        let mut map = HighlightMap::new();
        map.replace_layer(
            0,
            vec![HighlightSpan {
                start_byte: 0,
                end_byte: 10,
                scope: HighlightScope::Identifier,
                priority: 1,
                layer: 0,
            }],
        )?;
        map.replace_layer(
            1,
            vec![HighlightSpan {
                start_byte: 3,
                end_byte: 7,
                scope: HighlightScope::Keyword,
                priority: 10,
                layer: 1,
            }],
        )?;

        let resolved = map.resolve_range(0, 10);
        assert_eq!(resolved.len(), 3);
        assert_eq!(resolved[0].scope, HighlightScope::Identifier);
        assert_eq!(resolved[1].scope, HighlightScope::Keyword);
        assert_eq!(resolved[1].start_byte, 3);
        assert_eq!(resolved[1].end_byte, 7);
        assert_eq!(resolved[2].scope, HighlightScope::Identifier);

        map.shift_for_edit(0, 0, 5);
        assert_eq!(map.resolve_range(8, 12)[0].scope, HighlightScope::Keyword);
        Ok(())
    }
}
