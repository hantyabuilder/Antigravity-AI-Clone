//! Line-ending detection, mixed-EOL diagnostics, BOM stripping, and zero-copy normalization.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};
use tracing::debug;

/// Canonical newline convention detected or enforced for a text buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LineEnding {
    /// Unix line feed (`\n`).
    Lf,
    /// Windows carriage return + line feed (`\r\n`).
    CrLf,
    /// Legacy carriage return (`\r`).
    Cr,
}

impl LineEnding {
    /// Literal separator string corresponding to this line-ending variant.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lf => "\n",
            Self::CrLf => "\r\n",
            Self::Cr => "\r",
        }
    }
}

/// Counts of each line-ending style observed in a scanned buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineEndingStats {
    pub lf_count: usize,
    pub crlf_count: usize,
    pub cr_count: usize,
    pub dominant: LineEnding,
    pub is_mixed: bool,
}

impl LineEndingStats {
    /// Total newline terminators discovered in the scanned content.
    #[must_use]
    pub fn total_newlines(&self) -> usize {
        self.lf_count
            .saturating_add(self.crlf_count)
            .saturating_add(self.cr_count)
    }
}

/// Scans `text` and reports per-variant line-ending counts and mixed-EOL status.
#[must_use]
pub fn analyze_line_endings(text: &str, default_style: LineEnding) -> LineEndingStats {
    let bytes = text.as_bytes();
    let mut lf_count = 0usize;
    let mut crlf_count = 0usize;
    let mut cr_count = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        match bytes[i] {
            b'\r' => {
                if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                    crlf_count = crlf_count.saturating_add(1);
                    i += 2;
                } else {
                    cr_count = cr_count.saturating_add(1);
                    i += 1;
                }
            }
            b'\n' => {
                lf_count = lf_count.saturating_add(1);
                i += 1;
            }
            _ => {
                i += 1;
            }
        }
    }

    let variants_present = usize::from(lf_count > 0)
        + usize::from(crlf_count > 0)
        + usize::from(cr_count > 0);
    let dominant = if variants_present == 0 {
        default_style
    } else if crlf_count >= lf_count && crlf_count >= cr_count {
        LineEnding::CrLf
    } else if lf_count >= cr_count {
        LineEnding::Lf
    } else {
        LineEnding::Cr
    };

    LineEndingStats {
        lf_count,
        crlf_count,
        cr_count,
        dominant,
        is_mixed: variants_present > 1,
    }
}

/// Detects the dominant line-ending convention, falling back to `default_style` on single-line text.
#[must_use]
pub fn detect_line_ending(text: &str, default_style: LineEnding) -> LineEnding {
    analyze_line_endings(text, default_style).dominant
}

/// Normalizes all line terminators in `text` to `target`, borrowing zero-copy when already clean.
#[must_use]
pub fn normalize_line_endings<'a>(text: &'a str, target: LineEnding) -> Cow<'a, str> {
    let stats = analyze_line_endings(text, target);
    if stats.total_newlines() == 0 {
        return Cow::Borrowed(text);
    }
    let already_normalized = match target {
        LineEnding::Lf => stats.crlf_count == 0 && stats.cr_count == 0,
        LineEnding::CrLf => stats.lf_count == 0 && stats.cr_count == 0,
        LineEnding::Cr => stats.lf_count == 0 && stats.crlf_count == 0,
    };
    if already_normalized {
        return Cow::Borrowed(text);
    }

    let sep = target.as_str();
    let mut out = String::with_capacity(text.len().saturating_add(stats.total_newlines()));
    let bytes = text.as_bytes();
    let mut seg_start = 0usize;
    let mut i = 0usize;

    while i < bytes.len() {
        match bytes[i] {
            b'\r' => {
                out.push_str(&text[seg_start..i]);
                out.push_str(sep);
                if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                    i += 2;
                } else {
                    i += 1;
                }
                seg_start = i;
            }
            b'\n' => {
                out.push_str(&text[seg_start..i]);
                out.push_str(sep);
                i += 1;
                seg_start = i;
            }
            _ => {
                i += 1;
            }
        }
    }
    out.push_str(&text[seg_start..]);
    debug!(
        target: "editor_core",
        target = ?target,
        newlines = stats.total_newlines(),
        "normalized line endings"
    );
    Cow::Owned(out)
}

/// Strips a leading UTF-8 BOM (`\u{FEFF}`) when present, returning `(stripped, had_bom)`.
#[must_use]
pub fn strip_utf8_bom(text: &str) -> (&str, bool) {
    match text.strip_prefix('\u{FEFF}') {
        Some(rest) => (rest, true),
        None => (text, false),
    }
}

/// Returns `true` if `text` is empty or terminates with any recognized newline sequence.
#[must_use]
pub fn has_trailing_newline(text: &str) -> bool {
    text.is_empty() || text.ends_with('\n') || text.ends_with('\r')
}

/// Appends `style` when `text` is non-empty and lacks a trailing newline.
#[must_use]
pub fn ensure_final_newline<'a>(text: &'a str, style: LineEnding) -> Cow<'a, str> {
    if has_trailing_newline(text) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len().saturating_add(style.as_str().len()));
    out.push_str(text);
    out.push_str(style.as_str());
    Cow::Owned(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_mixed_endings_and_normalizes_zero_copy_when_clean() {
        let mixed = "a\r\nb\nc\rd";
        let stats = analyze_line_endings(mixed, LineEnding::Lf);
        assert!(stats.is_mixed);
        assert_eq!(stats.crlf_count, 1);
        assert_eq!(stats.lf_count, 1);
        assert_eq!(stats.cr_count, 1);

        let lf = normalize_line_endings(mixed, LineEnding::Lf);
        assert!(matches!(lf, Cow::Owned(_)));
        assert_eq!(lf.as_ref(), "a\nb\nc\nd");

        let clean = normalize_line_endings(lf.as_ref(), LineEnding::Lf);
        assert!(matches!(clean, Cow::Borrowed(_)));
    }

    #[test]
    fn strips_bom_and_ensures_final_newline() {
        let (stripped, had_bom) = strip_utf8_bom("\u{FEFF}hello");
        assert!(had_bom);
        assert_eq!(stripped, "hello");
        assert_eq!(ensure_final_newline(stripped, LineEnding::Lf).as_ref(), "hello\n");
        assert!(matches!(
            ensure_final_newline("hello\n", LineEnding::Lf),
            Cow::Borrowed(_)
        ));
    }
}
