//! Module `editor_core::multibuffer::excerpt_map`.
//!
//! Domain responsibility: binary-searched mapping between composite MultiBuffer
//! display rows (including optional file header rows) and underlying source
//! `(excerpt_id, path, buffer_line)` coordinates.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{EditorCoreError, Result};

use super::excerpt::ExcerptSpec;

/// Resolved target produced when looking up a composite MultiBuffer display row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExcerptRowTarget {
    pub excerpt_id: u64,
    pub path: String,
    pub buffer_line: Option<usize>,
    pub is_header: bool,
}

/// Positioned excerpt entry storing its starting display row and optional header count.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExcerptSpanEntry {
    pub spec: ExcerptSpec,
    pub display_start_row: usize,
    pub header_rows: usize,
}

impl ExcerptSpanEntry {
    /// Total display rows occupied by header + body lines.
    #[must_use]
    pub fn total_display_rows(&self) -> usize {
        self.header_rows.saturating_add(self.spec.len_lines())
    }

    /// Exclusive ending display row in the composite buffer.
    #[must_use]
    pub fn display_end_row_exclusive(&self) -> usize {
        self.display_start_row
            .saturating_add(self.total_display_rows())
    }
}

/// Composite row index supporting $O(\log K)$ translation between display rows and source excerpts.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExcerptMap {
    entries: Vec<ExcerptSpanEntry>,
    include_headers: bool,
    total_rows: usize,
}

impl ExcerptMap {
    /// Creates an empty excerpt map.
    #[must_use]
    pub fn new(include_headers: bool) -> Self {
        Self {
            entries: Vec::new(),
            include_headers,
            total_rows: 0,
        }
    }

    /// Rebuilds the composite row layout from `excerpts`, rejecting duplicate excerpt IDs.
    pub fn rebuild(&mut self, excerpts: Vec<ExcerptSpec>, include_headers: bool) -> Result<()> {
        let mut seen_ids = BTreeSet::new();
        for spec in &excerpts {
            if !seen_ids.insert(spec.id) {
                return Err(EditorCoreError::InvalidState(format!(
                    "duplicate excerpt id {} in ExcerptMap",
                    spec.id
                )));
            }
        }

        self.entries.clear();
        self.include_headers = include_headers;
        let mut cursor_row = 0usize;
        let header_rows = usize::from(include_headers);

        for spec in excerpts {
            let entry = ExcerptSpanEntry {
                display_start_row: cursor_row,
                header_rows,
                spec,
            };
            cursor_row = entry.display_end_row_exclusive();
            self.entries.push(entry);
        }
        self.total_rows = cursor_row;

        debug!(
            target: "editor_core",
            excerpts = self.entries.len(),
            total_rows = self.total_rows,
            include_headers,
            "rebuilt multibuffer ExcerptMap"
        );
        Ok(())
    }

    /// Translates a 0-based composite `display_row` into its [`ExcerptRowTarget`].
    #[must_use]
    pub fn resolve_display_row(&self, display_row: usize) -> Option<ExcerptRowTarget> {
        if display_row >= self.total_rows || self.entries.is_empty() {
            return None;
        }
        let idx = self
            .entries
            .partition_point(|e| e.display_start_row <= display_row)
            .saturating_sub(1);
        let entry = self.entries.get(idx)?;
        let rel = display_row.saturating_sub(entry.display_start_row);
        if rel < entry.header_rows {
            return Some(ExcerptRowTarget {
                excerpt_id: entry.spec.id,
                path: entry.spec.path.clone(),
                buffer_line: None,
                is_header: true,
            });
        }
        let body_row = rel.saturating_sub(entry.header_rows);
        let buffer_line = entry.spec.to_buffer_line(body_row)?;
        Some(ExcerptRowTarget {
            excerpt_id: entry.spec.id,
            path: entry.spec.path.clone(),
            buffer_line: Some(buffer_line),
            is_header: false,
        })
    }

    /// Maps `(excerpt_id, buffer_line)` back into a composite MultiBuffer display row.
    #[must_use]
    pub fn to_display_row(&self, excerpt_id: u64, buffer_line: usize) -> Option<usize> {
        let entry = self.entries.iter().find(|e| e.spec.id == excerpt_id)?;
        let body_row = entry.spec.to_excerpt_row(buffer_line)?;
        Some(
            entry
                .display_start_row
                .saturating_add(entry.header_rows)
                .saturating_add(body_row),
        )
    }

    /// Returns all excerpt entries belonging to `path` in display order.
    #[must_use]
    pub fn excerpts_for_path(&self, path: &str) -> Vec<&ExcerptSpanEntry> {
        self.entries
            .iter()
            .filter(|e| e.spec.path == path)
            .collect()
    }

    /// Total display rows across all excerpts and headers.
    #[must_use]
    pub const fn total_display_rows(&self) -> usize {
        self.total_rows
    }

    /// Number of registered excerpts.
    #[must_use]
    pub fn excerpt_count(&self) -> usize {
        self.entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_display_rows_and_headers_bidirectionally() -> Result<()> {
        let ex1 = ExcerptSpec::new(10, "src/lib.rs", 5, 8, 0, 50)?;
        let ex2 = ExcerptSpec::new(20, "src/main.rs", 12, 14, 0, 50)?;

        let mut map = ExcerptMap::new(true);
        map.rebuild(vec![ex1, ex2], true)?;

        assert_eq!(map.total_display_rows(), (1 + 3) + (1 + 2));

        let hdr1 = map
            .resolve_display_row(0)
            .ok_or_else(|| EditorCoreError::InvalidState("expected header row 0".to_owned()))?;
        assert!(hdr1.is_header);
        assert_eq!(hdr1.excerpt_id, 10);

        let body = map
            .resolve_display_row(5)
            .ok_or_else(|| EditorCoreError::InvalidState("expected row 5".to_owned()))?;
        assert!(!body.is_header);
        assert_eq!(body.path, "src/main.rs");
        assert_eq!(body.buffer_line, Some(12));

        assert_eq!(map.to_display_row(20, 13), Some(6));
        assert_eq!(map.to_display_row(20, 99), None);
        assert!(map.resolve_display_row(99).is_none());
        Ok(())
    }

    #[test]
    fn rejects_duplicate_excerpt_ids() -> Result<()> {
        let ex1 = ExcerptSpec::new(7, "a.rs", 0, 2, 0, 10)?;
        let ex2 = ExcerptSpec::new(7, "b.rs", 0, 2, 0, 10)?;
        let mut map = ExcerptMap::new(false);
        assert!(map.rebuild(vec![ex1, ex2], false).is_err());
        Ok(())
    }
}
