//! Hierarchical code folding map translating between buffer rows and visible display rows.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{EditorCoreError, Result};

/// Provenance explaining how a foldable region was discovered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FoldKind {
    Syntax,
    Indent,
    Marker,
    Manual,
}

/// Inclusive 0-based line range representing a single foldable block.
///
/// The header line (`start_line`) remains visible when folded; lines
/// `(start_line + 1)..=end_line` are hidden.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoldRange {
    pub start_line: usize,
    pub end_line: usize,
    pub kind: FoldKind,
    pub depth: u16,
    pub collapsed: bool,
    pub placeholder: String,
}

impl FoldRange {
    /// Number of lines hidden when this region is collapsed.
    #[must_use]
    pub fn hidden_line_count(&self) -> usize {
        self.end_line.saturating_sub(self.start_line)
    }
}

/// Fold registry supporting nested regions, level folding, and bi-directional row mapping.
#[derive(Debug, Clone, Default)]
pub struct FoldMap {
    /// Regions keyed by 0-based `start_line`.
    regions: BTreeMap<usize, FoldRange>,
}

impl FoldMap {
    /// Creates an empty [`FoldMap`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers or replaces a foldable region keyed by `start_line`.
    pub fn register_range(&mut self, range: FoldRange) -> Result<()> {
        if range.end_line <= range.start_line {
            return Err(EditorCoreError::InvalidState(format!(
                "fold range end_line ({}) must exceed start_line ({})",
                range.end_line, range.start_line
            )));
        }
        debug!(
            target: "editor_core",
            start = range.start_line,
            end = range.end_line,
            kind = ?range.kind,
            "registered fold region"
        );
        self.regions.insert(range.start_line, range);
        Ok(())
    }

    /// Toggles collapsed state for the region starting on `start_line`, returning the new state.
    pub fn toggle_at_line(&mut self, start_line: usize) -> Result<bool> {
        let region = self.regions.get_mut(&start_line).ok_or_else(|| {
            EditorCoreError::NotFound(format!("no fold region starts on line {start_line}"))
        })?;
        region.collapsed = !region.collapsed;
        Ok(region.collapsed)
    }

    /// Collapses every registered region.
    pub fn fold_all(&mut self) {
        for region in self.regions.values_mut() {
            region.collapsed = true;
        }
    }

    /// Expands every registered region.
    pub fn unfold_all(&mut self) {
        for region in self.regions.values_mut() {
            region.collapsed = false;
        }
    }

    /// Collapses regions at nesting depth `>= level` and expands shallower ones.
    pub fn fold_to_level(&mut self, level: u16) {
        for region in self.regions.values_mut() {
            region.collapsed = region.depth >= level;
        }
    }

    /// Returns `true` if `line` is concealed inside any collapsed enclosing region.
    #[must_use]
    pub fn is_line_hidden(&self, line: usize) -> bool {
        for region in self.regions.values() {
            if region.start_line >= line {
                break;
            }
            if region.collapsed && line > region.start_line && line <= region.end_line {
                return true;
            }
        }
        false
    }

    /// Computes total visible display rows for a buffer containing `total_buffer_lines`.
    #[must_use]
    pub fn visible_row_count(&self, total_buffer_lines: usize) -> usize {
        if total_buffer_lines == 0 {
            return 0;
        }
        let mut hidden = 0usize;
        let mut skip_until: Option<usize> = None;
        for region in self.regions.values() {
            if !region.collapsed || region.start_line >= total_buffer_lines {
                continue;
            }
            if let Some(end) = skip_until {
                if region.start_line <= end {
                    if region.end_line > end {
                        let extra = region
                            .end_line
                            .min(total_buffer_lines - 1)
                            .saturating_sub(end);
                        hidden = hidden.saturating_add(extra);
                        skip_until = Some(region.end_line);
                    }
                    continue;
                }
            }
            let clamped_end = region.end_line.min(total_buffer_lines - 1);
            hidden = hidden.saturating_add(clamped_end.saturating_sub(region.start_line));
            skip_until = Some(region.end_line);
        }
        total_buffer_lines.saturating_sub(hidden)
    }

    /// Maps a 0-based buffer row to its visible display row, returning `None` if hidden.
    #[must_use]
    pub fn buffer_to_display_row(&self, buffer_row: usize) -> Option<usize> {
        if self.is_line_hidden(buffer_row) {
            return None;
        }
        let mut hidden_before = 0usize;
        let mut skip_until: Option<usize> = None;
        for region in self.regions.values() {
            if region.start_line >= buffer_row {
                break;
            }
            if !region.collapsed {
                continue;
            }
            let clamped_end = region.end_line.min(buffer_row.saturating_sub(1));
            if let Some(end) = skip_until {
                if region.start_line <= end {
                    if clamped_end > end {
                        hidden_before = hidden_before.saturating_add(clamped_end.saturating_sub(end));
                        skip_until = Some(clamped_end);
                    }
                    continue;
                }
            }
            hidden_before = hidden_before.saturating_add(clamped_end.saturating_sub(region.start_line));
            skip_until = Some(clamped_end);
        }
        Some(buffer_row.saturating_sub(hidden_before))
    }

    /// Maps a 0-based display row back to its underlying 0-based buffer row.
    #[must_use]
    pub fn display_to_buffer_row(&self, display_row: usize, total_buffer_lines: usize) -> Option<usize> {
        let mut visible = 0usize;
        let mut buf_row = 0usize;
        while buf_row < total_buffer_lines {
            if !self.is_line_hidden(buf_row) {
                if visible == display_row {
                    return Some(buf_row);
                }
                visible = visible.saturating_add(1);
            }
            buf_row = buf_row.saturating_add(1);
        }
        None
    }

    /// Infers indentation-based fold regions from source text, replacing existing indent folds.
    pub fn rebuild_indent_folds(&mut self, text: &str, tab_width: usize) {
        self.regions.retain(|_, r| r.kind != FoldKind::Indent);
        let lines: Vec<&str> = text.lines().collect();
        let effective_tab = tab_width.max(1);
        let mut indents: Vec<Option<usize>> = Vec::with_capacity(lines.len());
        for line in &lines {
            if line.trim().is_empty() {
                indents.push(None);
            } else {
                let mut cols = 0usize;
                for ch in line.chars() {
                    match ch {
                        ' ' => cols = cols.saturating_add(1),
                        '\t' => cols = cols.saturating_add(effective_tab),
                        _ => break,
                    }
                }
                indents.push(Some(cols));
            }
        }

        let mut stack: Vec<(usize, usize)> = Vec::new();
        for (idx, indent_opt) in indents.iter().enumerate() {
            let Some(indent) = *indent_opt else {
                continue;
            };
            while let Some(&(open_line, open_indent)) = stack.last() {
                if indent <= open_indent {
                    stack.pop();
                    if let Some(end_line) = last_non_empty(&indents, open_line + 1, idx) {
                        if end_line > open_line {
                            let depth = stack.len().min(u16::MAX as usize) as u16;
                            self.regions.entry(open_line).or_insert(FoldRange {
                                start_line: open_line,
                                end_line,
                                kind: FoldKind::Indent,
                                depth,
                                collapsed: false,
                                placeholder: "...".to_owned(),
                            });
                        }
                    }
                } else {
                    break;
                }
            }
            if let Some(next_indent) = next_non_empty_indent(&indents, idx + 1) {
                if next_indent > indent {
                    stack.push((idx, indent));
                }
            }
        }

        let total = lines.len();
        while let Some((open_line, _)) = stack.pop() {
            if let Some(end_line) = last_non_empty(&indents, open_line + 1, total) {
                if end_line > open_line {
                    let depth = stack.len().min(u16::MAX as usize) as u16;
                    self.regions.entry(open_line).or_insert(FoldRange {
                        start_line: open_line,
                        end_line,
                        kind: FoldKind::Indent,
                        depth,
                        collapsed: false,
                        placeholder: "...".to_owned(),
                    });
                }
            }
        }
    }

    /// Returns the number of registered foldable regions.
    #[must_use]
    pub fn len(&self) -> usize {
        self.regions.len()
    }

    /// Returns `true` when no foldable regions are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }
}

fn last_non_empty(indents: &[Option<usize>], start: usize, end_exclusive: usize) -> Option<usize> {
    let mut idx = end_exclusive.min(indents.len());
    while idx > start {
        idx -= 1;
        if indents[idx].is_some() {
            return Some(idx);
        }
    }
    None
}

fn next_non_empty_indent(indents: &[Option<usize>], start: usize) -> Option<usize> {
    indents.iter().skip(start).find_map(|entry| *entry)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folds_nested_regions_and_maps_rows_bidirectionally() -> Result<()> {
        let mut map = FoldMap::new();
        map.register_range(FoldRange {
            start_line: 0,
            end_line: 5,
            kind: FoldKind::Syntax,
            depth: 0,
            collapsed: false,
            placeholder: "{ ... }".to_owned(),
        })?;
        map.register_range(FoldRange {
            start_line: 2,
            end_line: 4,
            kind: FoldKind::Syntax,
            depth: 1,
            collapsed: false,
            placeholder: "{ ... }".to_owned(),
        })?;

        assert_eq!(map.visible_row_count(7), 7);
        assert!(map.toggle_at_line(2)?);
        assert_eq!(map.visible_row_count(7), 5);
        assert_eq!(map.buffer_to_display_row(3), None);
        assert_eq!(map.buffer_to_display_row(5), Some(3));
        assert_eq!(map.display_to_buffer_row(3, 7), Some(5));

        assert!(map.toggle_at_line(0)?);
        assert_eq!(map.visible_row_count(7), 2);
        assert_eq!(map.buffer_to_display_row(6), Some(1));
        assert_eq!(map.display_to_buffer_row(1, 7), Some(6));
        Ok(())
    }

    #[test]
    fn infers_indent_folds_from_python_style_blocks() {
        let src = "def run():\n    if True:\n        work()\n    done()\n";
        let mut map = FoldMap::new();
        map.rebuild_indent_folds(src, 4);
        assert_eq!(map.len(), 2);
        map.fold_to_level(1);
        assert!(!map.is_line_hidden(1));
        assert!(map.is_line_hidden(2));
        assert!(!map.is_line_hidden(3));
    }
}
