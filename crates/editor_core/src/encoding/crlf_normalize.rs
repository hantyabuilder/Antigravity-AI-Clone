//! Module `editor_core::encoding::crlf_normalize`.
//!
//! Domain responsibility: streaming/chunked CRLF-to-LF and LF-to-CRLF line-ending
//! conversion preserving lone trailing `\r` across chunk boundaries, plus per-line
//! stripped slice iteration for diff and search pipelines.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::encoding::line_ending::LineEnding;

/// Incremental line-ending normalizer safe across arbitrary UTF-8 chunk boundaries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StreamingEolNormalizer {
    target: LineEnding,
    pending_cr: bool,
    converted_count: usize,
}

impl StreamingEolNormalizer {
    /// Creates a streaming normalizer converting all incoming line terminators to `target`.
    #[must_use]
    pub fn new(target: LineEnding) -> Self {
        Self {
            target,
            pending_cr: false,
            converted_count: 0,
        }
    }

    /// Feeds the next UTF-8 `chunk` and returns normalized text for that chunk.
    pub fn push_chunk(&mut self, chunk: &str) -> String {
        let mut out = String::with_capacity(chunk.len().saturating_add(4));
        let sep = self.target.as_str();
        let bytes = chunk.as_bytes();
        let mut i = 0usize;

        if self.pending_cr {
            self.pending_cr = false;
            out.push_str(sep);
            self.converted_count = self.converted_count.saturating_add(1);
            if !bytes.is_empty() && bytes[0] == b'\n' {
                i = 1;
            }
        }

        let mut seg_start = i;
        while i < bytes.len() {
            match bytes[i] {
                b'\r' => {
                    out.push_str(&chunk[seg_start..i]);
                    if i + 1 < bytes.len() {
                        out.push_str(sep);
                        self.converted_count = self.converted_count.saturating_add(1);
                        if bytes[i + 1] == b'\n' {
                            i += 2;
                        } else {
                            i += 1;
                        }
                        seg_start = i;
                    } else {
                        self.pending_cr = true;
                        seg_start = bytes.len();
                        break;
                    }
                }
                b'\n' => {
                    out.push_str(&chunk[seg_start..i]);
                    out.push_str(sep);
                    self.converted_count = self.converted_count.saturating_add(1);
                    i += 1;
                    seg_start = i;
                }
                _ => {
                    i += 1;
                }
            }
        }

        if seg_start < bytes.len() {
            out.push_str(&chunk[seg_start..]);
        }
        out
    }

    /// Flushes any trailing `\r` held at EOF and returns the final emitted fragment.
    pub fn finish(&mut self) -> String {
        if self.pending_cr {
            self.pending_cr = false;
            self.converted_count = self.converted_count.saturating_add(1);
            debug!(
                target: "editor_core",
                converted_count = self.converted_count,
                "finished streaming EOL normalization"
            );
            return self.target.as_str().to_owned();
        }
        String::new()
    }

    /// Total number of line terminators normalized so far.
    #[must_use]
    pub fn converted_count(&self) -> usize {
        self.converted_count
    }
}

/// Splits `text` into line contents without trailing `\r\n`, `\n`, or `\r`.
#[must_use]
pub fn split_lines_stripped(text: &str) -> Vec<&str> {
    if text.is_empty() {
        return Vec::new();
    }
    let bytes = text.as_bytes();
    let mut lines = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] == b'\r' {
            lines.push(&text[start..i]);
            if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                i += 2;
            } else {
                i += 1;
            }
            start = i;
        } else if bytes[i] == b'\n' {
            lines.push(&text[start..i]);
            i += 1;
            start = i;
        } else {
            i += 1;
        }
    }
    if start < text.len() {
        lines.push(&text[start..]);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_split_crlf_across_chunk_boundary() {
        let mut norm = StreamingEolNormalizer::new(LineEnding::Lf);
        let p1 = norm.push_chunk("alpha\r");
        let p2 = norm.push_chunk("\nbeta\r");
        let p3 = norm.push_chunk("gamma");
        let tail = norm.finish();
        let combined = format!("{p1}{p2}{p3}{tail}");
        assert_eq!(combined, "alpha\nbeta\ngamma");
        assert_eq!(norm.converted_count(), 2);
    }

    #[test]
    fn splits_lines_stripped_across_mixed_endings() {
        assert_eq!(
            split_lines_stripped("one\r\ntwo\nthree\rfour"),
            vec!["one", "two", "three", "four"]
        );
    }
}
