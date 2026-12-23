//! Module `editor_core::rope::rope_metrics`.
//!
//! Domain responsibility: line-ending classification, indentation profiling,
//! line-length histograms, leaf chunk fragmentation statistics, and wrap-row
//! estimation over [`TextSummary`] and rope leaf slices.

use serde::{Deserialize, Serialize};

use super::buffer::TextSummary;

/// Observed line-ending distribution across a rope buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LineEndingProfile {
    #[default]
    Empty,
    Lf,
    Crlf,
    Cr,
    Mixed,
}

/// Dominant indentation convention inferred from leading whitespace.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IndentStyleEstimate {
    #[default]
    Unknown,
    Spaces { width: u8 },
    Tabs,
    Mixed,
}

/// Line-length bucket distribution aiding soft-wrap and performance heuristics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct LineLengthHistogram {
    pub le_80: usize,
    pub len_81_120: usize,
    pub len_121_200: usize,
    pub gt_200: usize,
    pub max_line_bytes: usize,
    pub max_line_chars: usize,
}

impl LineLengthHistogram {
    /// Records one logical line's byte and character lengths.
    pub fn record(&mut self, line_bytes: usize, line_chars: usize) {
        self.max_line_bytes = self.max_line_bytes.max(line_bytes);
        self.max_line_chars = self.max_line_chars.max(line_chars);
        if line_chars <= 80 {
            self.le_80 = self.le_80.saturating_add(1);
        } else if line_chars <= 120 {
            self.len_81_120 = self.len_81_120.saturating_add(1);
        } else if line_chars <= 200 {
            self.len_121_200 = self.len_121_200.saturating_add(1);
        } else {
            self.gt_200 = self.gt_200.saturating_add(1);
        }
    }

    /// Total logical lines classified into buckets.
    #[must_use]
    pub const fn total_lines(&self) -> usize {
        self.le_80 + self.len_81_120 + self.len_121_200 + self.gt_200
    }
}

/// Structural health report describing leaf B-tree chunk sizing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ChunkFragmentationReport {
    pub leaf_count: usize,
    pub min_chunk_bytes: usize,
    pub max_chunk_bytes: usize,
    pub mean_chunk_bytes: f32,
    pub empty_chunks: usize,
    pub underfilled_chunks: usize,
}

impl ChunkFragmentationReport {
    /// Returns `true` when compaction/coalescing would meaningfully reduce leaf overhead.
    #[must_use]
    pub fn needs_compaction(&self) -> bool {
        if self.empty_chunks > 0 {
            return true;
        }
        self.leaf_count > 4 && self.underfilled_chunks.saturating_mul(2) > self.leaf_count
    }
}

/// Aggregated structural and typographic metrics for a rope document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RopeDocumentMetrics {
    pub bytes: usize,
    pub chars: usize,
    pub lines: usize,
    pub utf16_units: usize,
    pub non_empty_lines: usize,
    pub blank_lines: usize,
    pub ascii_only: bool,
    pub eol_profile: LineEndingProfile,
    pub indent_estimate: IndentStyleEstimate,
    pub histogram: LineLengthHistogram,
    pub fragmentation: ChunkFragmentationReport,
}

impl RopeDocumentMetrics {
    /// Estimates total wrapped display rows given `wrap_width` columns (minimum 1).
    #[must_use]
    pub fn estimate_wrapped_rows(&self, wrap_width: usize) -> usize {
        let width = wrap_width.max(1);
        let base_lines = self.histogram.total_lines().max(1);
        if self.histogram.max_line_chars <= width {
            return base_lines;
        }
        let extra_81_120 = if width < 120 {
            self.histogram.len_81_120
        } else {
            0
        };
        let extra_121_200 = if width < 200 {
            self.histogram.len_121_200.saturating_mul(200 / width)
        } else {
            0
        };
        let extra_gt_200 = self
            .histogram
            .gt_200
            .saturating_mul(self.histogram.max_line_chars.div_ceil(width));
        base_lines
            .saturating_add(extra_81_120)
            .saturating_add(extra_121_200)
            .saturating_add(extra_gt_200)
    }

    /// Converts core metrics into a [`TextSummary`] equivalent.
    #[must_use]
    pub const fn to_text_summary(&self) -> TextSummary {
        TextSummary {
            bytes: self.bytes,
            chars: self.chars,
            lines: self.lines,
            utf16_units: self.utf16_units,
        }
    }
}

/// Computes full [`RopeDocumentMetrics`] across raw leaf slices in one streaming pass.
#[must_use]
pub fn compute_rope_metrics(chunks: &[&str]) -> RopeDocumentMetrics {
    let mut bytes = 0usize;
    let mut chars = 0usize;
    let mut lines = 0usize;
    let mut utf16_units = 0usize;
    let mut ascii_only = true;

    let mut lf_count = 0usize;
    let mut crlf_count = 0usize;
    let mut cr_count = 0usize;

    let mut min_chunk = usize::MAX;
    let mut max_chunk = 0usize;
    let mut empty_chunks = 0usize;
    let mut underfilled_chunks = 0usize;

    let mut joined = String::new();
    for &chunk in chunks {
        let len = chunk.len();
        bytes = bytes.saturating_add(len);
        if len == 0 {
            empty_chunks = empty_chunks.saturating_add(1);
        } else if len < 64 {
            underfilled_chunks = underfilled_chunks.saturating_add(1);
        }
        min_chunk = min_chunk.min(len);
        max_chunk = max_chunk.max(len);
        if !chunk.is_ascii() {
            ascii_only = false;
        }
        for ch in chunk.chars() {
            chars = chars.saturating_add(1);
            if ch == '\n' {
                lines = lines.saturating_add(1);
            }
            utf16_units = utf16_units.saturating_add(ch.len_utf16());
        }
        joined.push_str(chunk);
    }

    let raw_bytes = joined.as_bytes();
    let mut idx = 0usize;
    while idx < raw_bytes.len() {
        match raw_bytes[idx] {
            b'\r' => {
                if idx + 1 < raw_bytes.len() && raw_bytes[idx + 1] == b'\n' {
                    crlf_count = crlf_count.saturating_add(1);
                    idx += 2;
                    continue;
                }
                cr_count = cr_count.saturating_add(1);
            }
            b'\n' => {
                lf_count = lf_count.saturating_add(1);
            }
            _ => {}
        }
        idx += 1;
    }

    let eol_profile = match (lf_count > 0, crlf_count > 0, cr_count > 0) {
        (false, false, false) => LineEndingProfile::Empty,
        (true, false, false) => LineEndingProfile::Lf,
        (false, true, false) => LineEndingProfile::Crlf,
        (false, false, true) => LineEndingProfile::Cr,
        _ => LineEndingProfile::Mixed,
    };

    let mut histogram = LineLengthHistogram::default();
    let mut non_empty_lines = 0usize;
    let mut blank_lines = 0usize;
    let mut space_indented = 0usize;
    let mut tab_indented = 0usize;
    let mut min_space_indent = usize::MAX;

    for raw_line in joined.split('\n') {
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        histogram.record(line.len(), line.chars().count());
        if line.trim().is_empty() {
            blank_lines = blank_lines.saturating_add(1);
        } else {
            non_empty_lines = non_empty_lines.saturating_add(1);
            if line.starts_with('\t') {
                tab_indented = tab_indented.saturating_add(1);
            } else if line.starts_with(' ') {
                let spaces = line.bytes().take_while(|&b| b == b' ').count();
                if spaces >= 2 {
                    space_indented = space_indented.saturating_add(1);
                    min_space_indent = min_space_indent.min(spaces);
                }
            }
        }
    }

    let indent_estimate = match (space_indented > 0, tab_indented > 0) {
        (false, false) => IndentStyleEstimate::Unknown,
        (true, false) => {
            let width = u8::try_from(min_space_indent.clamp(2, 8)).unwrap_or(4);
            IndentStyleEstimate::Spaces { width }
        }
        (false, true) => IndentStyleEstimate::Tabs,
        (true, true) => IndentStyleEstimate::Mixed,
    };

    let leaf_count = chunks.len();
    let mean_chunk_bytes = if leaf_count == 0 {
        0.0
    } else {
        (bytes as f32) / (leaf_count as f32)
    };

    RopeDocumentMetrics {
        bytes,
        chars,
        lines,
        utf16_units,
        non_empty_lines,
        blank_lines,
        ascii_only,
        eol_profile,
        indent_estimate,
        histogram,
        fragmentation: ChunkFragmentationReport {
            leaf_count,
            min_chunk_bytes: if leaf_count == 0 { 0 } else { min_chunk },
            max_chunk_bytes: max_chunk,
            mean_chunk_bytes,
            empty_chunks,
            underfilled_chunks,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measures_crlf_utf16_and_space_indentation() {
        let chunks = ["fn main() {\r\n    let s = \"🦀\";\r\n", "}\r\n"];
        let metrics = compute_rope_metrics(&chunks);
        assert_eq!(metrics.eol_profile, LineEndingProfile::Crlf);
        assert_eq!(
            metrics.indent_estimate,
            IndentStyleEstimate::Spaces { width: 4 }
        );
        assert!(!metrics.ascii_only);
        assert_eq!(metrics.lines, 3);
        assert!(metrics.utf16_units > metrics.chars);
        assert_eq!(metrics.non_empty_lines, 3);
    }

    #[test]
    fn detects_fragmentation_and_mixed_line_endings() {
        let chunks = ["a\n", "b\r\n", "", "c", "d", "e"];
        let metrics = compute_rope_metrics(&chunks);
        assert_eq!(metrics.eol_profile, LineEndingProfile::Mixed);
        assert_eq!(metrics.fragmentation.empty_chunks, 1);
        assert!(metrics.fragmentation.needs_compaction());
    }
}
