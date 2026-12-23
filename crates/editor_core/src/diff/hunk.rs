//! Module `editor_core::diff::hunk`.
//!
//! Domain responsibility: unified diff hunk parser, line-count invariant
//! checker, reversible hunk inversion, and selective hunk application.

use crate::error::{EditorCoreError, Result};
use serde::{Deserialize, Serialize};
use tracing::debug;

/// Classification of a line inside a unified diff hunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HunkLineKind {
    Context,
    Delete,
    Insert,
}

/// Single line inside a [`UnifiedHunk`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HunkLine {
    pub kind: HunkLineKind,
    pub text: String,
}

/// Validated unified diff hunk (`@@ -old_start,old_count +new_start,new_count @@`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnifiedHunk {
    pub old_start: usize,
    pub old_count: usize,
    pub new_start: usize,
    pub new_count: usize,
    pub section_heading: Option<String>,
    pub lines: Vec<HunkLine>,
}

impl UnifiedHunk {
    /// Parses a unified diff hunk header (`@@ -l,s +l,s @@ [heading]`) and body lines.
    pub fn parse(header: &str, body: &[&str]) -> Result<Self> {
        let trimmed = header.trim();
        let after_prefix = trimmed.strip_prefix("@@").ok_or_else(|| {
            EditorCoreError::InvalidState(format!("invalid unified hunk header: '{trimmed}'"))
        })?;
        let close_pos = after_prefix.find("@@").ok_or_else(|| {
            EditorCoreError::InvalidState(format!("unclosed unified hunk header: '{trimmed}'"))
        })?;

        let range_spec = after_prefix[..close_pos].trim();
        let heading_raw = after_prefix[(close_pos + 2)..].trim();
        let section_heading = if heading_raw.is_empty() {
            None
        } else {
            Some(heading_raw.to_owned())
        };

        let mut parts = range_spec.split_whitespace();
        let old_part = parts.next().ok_or_else(|| {
            EditorCoreError::InvalidState("missing old range in hunk header".to_owned())
        })?;
        let new_part = parts.next().ok_or_else(|| {
            EditorCoreError::InvalidState("missing new range in hunk header".to_owned())
        })?;

        let (old_start, old_count) = parse_range_token(old_part, '-')?;
        let (new_start, new_count) = parse_range_token(new_part, '+')?;

        let mut lines = Vec::with_capacity(body.len());
        let mut observed_old = 0usize;
        let mut observed_new = 0usize;

        for &raw_line in body {
            if raw_line.starts_with("\\ No newline at end of file") {
                continue;
            }
            if let Some(rest) = raw_line.strip_prefix(' ') {
                lines.push(HunkLine {
                    kind: HunkLineKind::Context,
                    text: rest.to_owned(),
                });
                observed_old += 1;
                observed_new += 1;
            } else if let Some(rest) = raw_line.strip_prefix('-') {
                lines.push(HunkLine {
                    kind: HunkLineKind::Delete,
                    text: rest.to_owned(),
                });
                observed_old += 1;
            } else if let Some(rest) = raw_line.strip_prefix('+') {
                lines.push(HunkLine {
                    kind: HunkLineKind::Insert,
                    text: rest.to_owned(),
                });
                observed_new += 1;
            } else {
                return Err(EditorCoreError::InvalidState(format!(
                    "unexpected unified diff line prefix: '{raw_line}'"
                )));
            }
        }

        if observed_old != old_count || observed_new != new_count {
            return Err(EditorCoreError::InvalidState(format!(
                "hunk line counts ({observed_old} old, {observed_new} new) disagree with header ({old_count}, {new_count})"
            )));
        }

        debug!(
            target: "editor_core",
            old_start,
            old_count,
            new_start,
            new_count,
            "parsed UnifiedHunk"
        );
        Ok(Self {
            old_start,
            old_count,
            new_start,
            new_count,
            section_heading,
            lines,
        })
    }

    /// Net line count delta (`added - deleted`).
    #[must_use]
    pub fn net_delta(&self) -> isize {
        (self.new_count as isize) - (self.old_count as isize)
    }

    /// Returns the inverse hunk swapping additions and deletions for one-click revert.
    #[must_use]
    pub fn invert(&self) -> Self {
        let lines = self
            .lines
            .iter()
            .map(|l| HunkLine {
                kind: match l.kind {
                    HunkLineKind::Context => HunkLineKind::Context,
                    HunkLineKind::Delete => HunkLineKind::Insert,
                    HunkLineKind::Insert => HunkLineKind::Delete,
                },
                text: l.text.clone(),
            })
            .collect();

        Self {
            old_start: self.new_start,
            old_count: self.new_count,
            new_start: self.old_start,
            new_count: self.old_count,
            section_heading: self.section_heading.clone(),
            lines,
        }
    }

    /// Formats this hunk in standard unified diff syntax.
    #[must_use]
    pub fn render_unified(&self) -> String {
        let mut out = match &self.section_heading {
            Some(heading) => format!(
                "@@ -{},{} +{},{} @@ {heading}\n",
                self.old_start, self.old_count, self.new_start, self.new_count
            ),
            None => format!(
                "@@ -{},{} +{},{} @@\n",
                self.old_start, self.old_count, self.new_start, self.new_count
            ),
        };

        for line in &self.lines {
            let prefix = match line.kind {
                HunkLineKind::Context => ' ',
                HunkLineKind::Delete => '-',
                HunkLineKind::Insert => '+',
            };
            out.push(prefix);
            out.push_str(&line.text);
            out.push('\n');
        }
        out
    }

    /// Applies this single hunk to `source_lines`, verifying context/deletion matches.
    pub fn apply_to_lines(&self, source_lines: &[&str]) -> Result<Vec<String>> {
        let zero_based_start = if self.old_count == 0 {
            self.old_start
        } else {
            self.old_start.saturating_sub(1)
        };
        let end_idx = zero_based_start.saturating_add(self.old_count);
        if end_idx > source_lines.len() {
            return Err(EditorCoreError::InvalidState(format!(
                "hunk range [{}..{end_idx}) exceeds file length ({})",
                zero_based_start,
                source_lines.len()
            )));
        }

        let mut out: Vec<String> = source_lines[..zero_based_start]
            .iter()
            .map(|s| (*s).to_owned())
            .collect();

        let mut cursor = zero_based_start;
        for line in &self.lines {
            match line.kind {
                HunkLineKind::Context => {
                    if source_lines[cursor] != line.text {
                        return Err(EditorCoreError::InvalidState(format!(
                            "context mismatch at line {}",
                            cursor + 1
                        )));
                    }
                    out.push(line.text.clone());
                    cursor += 1;
                }
                HunkLineKind::Delete => {
                    if source_lines[cursor] != line.text {
                        return Err(EditorCoreError::InvalidState(format!(
                            "deletion mismatch at line {}",
                            cursor + 1
                        )));
                    }
                    cursor += 1;
                }
                HunkLineKind::Insert => {
                    out.push(line.text.clone());
                }
            }
        }

        out.extend(source_lines[cursor..].iter().map(|s| (*s).to_owned()));
        Ok(out)
    }
}

fn parse_range_token(token: &str, expected_prefix: char) -> Result<(usize, usize)> {
    let body = token.strip_prefix(expected_prefix).ok_or_else(|| {
        EditorCoreError::InvalidState(format!(
            "expected '{expected_prefix}' prefix in hunk range token '{token}'"
        ))
    })?;
    match body.split_once(',') {
        Some((start_s, count_s)) => {
            let start = start_s.parse::<usize>().map_err(|_| {
                EditorCoreError::InvalidState(format!("invalid hunk start '{start_s}'"))
            })?;
            let count = count_s.parse::<usize>().map_err(|_| {
                EditorCoreError::InvalidState(format!("invalid hunk count '{count_s}'"))
            })?;
            Ok((start, count))
        }
        None => {
            let start = body.parse::<usize>().map_err(|_| {
                EditorCoreError::InvalidState(format!("invalid hunk start '{body}'"))
            })?;
            Ok((start, 1))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_applies_and_reverses_unified_hunk() -> Result<()> {
        let header = "@@ -2,3 +2,4 @@ fn demo()";
        let body = [
            " let a = 1;",
            "-let b = 2;",
            "+let b = 20;",
            "+let c = 30;",
            " a + b",
        ];
        let hunk = UnifiedHunk::parse(header, &body)?;
        assert_eq!(hunk.net_delta(), 1);

        let src = ["fn demo() {", "let a = 1;", "let b = 2;", "a + b", "}"];
        let applied = hunk.apply_to_lines(&src)?;
        assert_eq!(
            applied,
            vec!["fn demo() {", "let a = 1;", "let b = 20;", "let c = 30;", "a + b", "}"]
        );

        let applied_refs: Vec<&str> = applied.iter().map(String::as_str).collect();
        let reverted = hunk.invert().apply_to_lines(&applied_refs)?;
        assert_eq!(reverted, src);
        Ok(())
    }

    #[test]
    fn rejects_mismatched_hunk_line_counts() {
        let bad = UnifiedHunk::parse("@@ -1,5 +1,2 @@", &[" same"]);
        assert!(bad.is_err());
    }
}
