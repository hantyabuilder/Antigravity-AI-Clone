//! Module `editor_core::diff::unified_patch`.
//!
//! Domain responsibility: multi-file unified patch parser, header normalizer
//! (`a/` / `b/` stripping), multi-hunk document assembly, and deterministic
//! reversible patch application.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::error::{EditorCoreError, Result};

use super::hunk::UnifiedHunk;

/// Single file modification block inside a multi-file unified patch.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatchFile {
    pub old_path: String,
    pub new_path: String,
    pub hunks: Vec<UnifiedHunk>,
}

impl PatchFile {
    /// Total inserted lines across all hunks in this file.
    #[must_use]
    pub fn insertion_count(&self) -> usize {
        self.hunks.iter().map(UnifiedHunk::insertion_count).sum()
    }

    /// Total deleted lines across all hunks in this file.
    #[must_use]
    pub fn deletion_count(&self) -> usize {
        self.hunks.iter().map(UnifiedHunk::deletion_count).sum()
    }

    /// Formats this file patch back into canonical unified diff syntax.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "--- a/{}", self.old_path);
        let _ = writeln!(out, "+++ b/{}", self.new_path);
        for hunk in &self.hunks {
            let _ = out.write_str(&hunk.render());
        }
        out
    }

    /// Applies every hunk sequentially against `source_lines`.
    pub fn apply_to_lines(&self, source_lines: &[&str]) -> Result<Vec<String>> {
        let mut buf: Vec<String> = source_lines.iter().map(|s| (*s).to_owned()).collect();
        let mut line_shift: isize = 0;

        for hunk in &self.hunks {
            let adjusted_start = ((hunk.old_start as isize) + line_shift).max(1) as usize;
            let shifted = UnifiedHunk {
                old_start: adjusted_start,
                ..hunk.clone()
            };
            let refs: Vec<&str> = buf.iter().map(String::as_str).collect();
            buf = shifted.apply_to_lines(&refs)?;
            let delta = (hunk.new_count as isize) - (hunk.old_count as isize);
            line_shift += delta;
        }
        Ok(buf)
    }
}

/// Complete multi-file unified patch document.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PatchDocument {
    pub files: Vec<PatchFile>,
}

impl PatchDocument {
    /// Parses standard unified diff text containing one or more file headers and hunks.
    pub fn parse(raw: &str) -> Result<Self> {
        let lines: Vec<&str> = raw.lines().collect();
        let mut files = Vec::new();
        let mut i = 0usize;

        while i < lines.len() {
            if !lines[i].starts_with("--- ") {
                i += 1;
                continue;
            }
            let old_path = strip_git_prefix(lines[i].trim_start_matches("--- ").trim());
            if i + 1 >= lines.len() || !lines[i + 1].starts_with("+++ ") {
                return Err(EditorCoreError::InvalidState(format!(
                    "expected '+++ ' header after '--- ' on line {}",
                    i + 1
                )));
            }
            let new_path = strip_git_prefix(lines[i + 1].trim_start_matches("+++ ").trim());
            i += 2;

            let mut hunks = Vec::new();
            while i < lines.len() && !lines[i].starts_with("--- ") {
                if lines[i].starts_with("@@") {
                    let header = lines[i];
                    i += 1;
                    let body_start = i;
                    while i < lines.len()
                        && !lines[i].starts_with("@@")
                        && !lines[i].starts_with("--- ")
                        && !lines[i].starts_with("diff --git ")
                    {
                        i += 1;
                    }
                    let hunk = UnifiedHunk::parse(header, &lines[body_start..i])?;
                    hunks.push(hunk);
                } else {
                    i += 1;
                }
            }

            if hunks.is_empty() {
                return Err(EditorCoreError::InvalidState(format!(
                    "patch file '{new_path}' contains no valid hunks"
                )));
            }
            files.push(PatchFile {
                old_path,
                new_path,
                hunks,
            });
        }

        if files.is_empty() {
            return Err(EditorCoreError::InvalidState(
                "unified patch contains no file headers".to_owned(),
            ));
        }
        Ok(Self { files })
    }

    /// Total files modified across this patch document.
    #[must_use]
    pub fn file_count(&self) -> usize {
        self.files.len()
    }
}

fn strip_git_prefix(raw: &str) -> String {
    let clean = raw.split('\t').next().unwrap_or(raw).trim();
    clean
        .strip_prefix("a/")
        .or_else(|| clean.strip_prefix("b/"))
        .unwrap_or(clean)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_renders_and_applies_unified_patch() -> Result<()> {
        let patch_text = "\
diff --git a/src/lib.rs b/src/lib.rs
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,3 +1,4 @@
 pub fn greet() {
-    println!(\"hi\");
+    println!(\"hello\");
+    println!(\"world\");
 }
";
        let doc = PatchDocument::parse(patch_text)?;
        assert_eq!(doc.file_count(), 1);
        assert_eq!(doc.files[0].insertion_count(), 2);
        assert_eq!(doc.files[0].deletion_count(), 1);

        let updated = doc.files[0].apply_to_lines(&["pub fn greet() {", "    println!(\"hi\");", "}"])?;
        assert_eq!(updated.len(), 4);
        assert!(doc.files[0].render().contains("--- a/src/lib.rs"));
        Ok(())
    }

    #[test]
    fn rejects_empty_or_header_only_patch() {
        assert!(PatchDocument::parse("not a patch").is_err());
        assert!(PatchDocument::parse("--- a/x.rs\n+++ b/x.rs\n").is_err());
    }
}
