//! Module `editor_core::diff::hunk_header`.
//!
//! Domain responsibility: parsing and formatting unified diff `@@ -a,b +c,d @@`
//! hunk headers (including optional function/section context labels) with strict
//! integer validation.

use serde::{Deserialize, Serialize};

use crate::error::{EditorCoreError, Result};

/// Parsed unified diff hunk header (`@@ -old_start,old_count +new_start,new_count @@ [context]`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HunkHeader {
    pub old_start: usize,
    pub old_count: usize,
    pub new_start: usize,
    pub new_count: usize,
    pub section_context: Option<String>,
}

impl HunkHeader {
    /// Parses a single unified diff hunk header line.
    pub fn parse(line: &str) -> Result<Self> {
        let trimmed = line.trim();
        let after_prefix = trimmed.strip_prefix("@@ ").ok_or_else(|| {
            EditorCoreError::InvalidState("hunk header must start with '@@ '".to_owned())
        })?;

        let (ranges_part, context_part) = after_prefix.split_once(" @@").ok_or_else(|| {
            EditorCoreError::InvalidState("hunk header missing closing ' @@'".to_owned())
        })?;

        let mut parts = ranges_part.split_whitespace();
        let old_raw = parts.next().ok_or_else(|| {
            EditorCoreError::InvalidState("hunk header missing old range".to_owned())
        })?;
        let new_raw = parts.next().ok_or_else(|| {
            EditorCoreError::InvalidState("hunk header missing new range".to_owned())
        })?;

        let (old_start, old_count) = parse_side_range(old_raw, '-')?;
        let (new_start, new_count) = parse_side_range(new_raw, '+')?;

        let section = context_part.trim();
        let section_context = if section.is_empty() {
            None
        } else {
            Some(section.to_owned())
        };

        Ok(Self {
            old_start,
            old_count,
            new_start,
            new_count,
            section_context,
        })
    }

    /// Formats this header back into canonical unified diff `@@ ... @@` notation.
    #[must_use]
    pub fn format_header(&self) -> String {
        let base = format!(
            "@@ -{},{} +{},{} @@",
            self.old_start, self.old_count, self.new_start, self.new_count
        );
        match &self.section_context {
            Some(ctx) if !ctx.is_empty() => format!("{base} {ctx}"),
            _ => base,
        }
    }
}

fn parse_side_range(raw: &str, expected_prefix: char) -> Result<(usize, usize)> {
    let body = raw.strip_prefix(expected_prefix).ok_or_else(|| {
        EditorCoreError::InvalidState(format!("expected '{expected_prefix}' range prefix in '{raw}'"))
    })?;

    if let Some((start_s, count_s)) = body.split_once(',') {
        let start = start_s.parse::<usize>().map_err(|_| {
            EditorCoreError::InvalidState(format!("invalid hunk start '{start_s}'"))
        })?;
        let count = count_s.parse::<usize>().map_err(|_| {
            EditorCoreError::InvalidState(format!("invalid hunk count '{count_s}'"))
        })?;
        Ok((start, count))
    } else {
        let start = body.parse::<usize>().map_err(|_| {
            EditorCoreError::InvalidState(format!("invalid hunk start '{body}'"))
        })?;
        Ok((start, 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_and_single_line_headers() {
        let parsed = HunkHeader::parse("@@ -42,7 +45,10 @@ fn resolve_path()").ok();
        assert_eq!(
            parsed,
            Some(HunkHeader {
                old_start: 42,
                old_count: 7,
                new_start: 45,
                new_count: 10,
                section_context: Some("fn resolve_path()".to_owned()),
            })
        );

        let short = HunkHeader::parse("@@ -1 +1,3 @@").ok();
        assert_eq!(
            short.as_ref().map(HunkHeader::format_header),
            Some("@@ -1,1 +1,3 @@".to_owned())
        );
    }
}
