//! Module `editor_core::diff::conflict_marker`.
//!
//! Domain responsibility: parsing 2-way (`<<<<<<<`/`=======`/`>>>>>>>`) and
//! diff3 (`|||||||`) Git merge conflict blocks and applying user/agent
//! resolutions (`AcceptCurrent`, `AcceptIncoming`, `AcceptBoth`).

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{EditorCoreError, Result};

/// Resolution action chosen by the user or merge agent for a single conflict block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConflictResolution {
    AcceptCurrent,
    AcceptIncoming,
    AcceptBoth,
}

/// Parsed merge conflict region indexed by 0-based inclusive/exclusive line numbers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MergeConflictBlock {
    pub start_line: usize,
    pub end_line_exclusive: usize,
    pub ours_label: String,
    pub theirs_label: String,
    pub ours_lines: Vec<String>,
    pub base_lines: Option<Vec<String>>,
    pub theirs_lines: Vec<String>,
}

impl MergeConflictBlock {
    /// Produces the resolved replacement lines according to `choice`.
    #[must_use]
    pub fn resolved_lines(&self, choice: ConflictResolution) -> Vec<String> {
        match choice {
            ConflictResolution::AcceptCurrent => self.ours_lines.clone(),
            ConflictResolution::AcceptIncoming => self.theirs_lines.clone(),
            ConflictResolution::AcceptBoth => {
                let mut combined = Vec::with_capacity(self.ours_lines.len() + self.theirs_lines.len());
                combined.extend(self.ours_lines.iter().cloned());
                combined.extend(self.theirs_lines.iter().cloned());
                combined
            }
        }
    }
}

/// Scans `text` for Git merge conflict markers and returns all well-formed blocks.
pub fn parse_conflict_markers(text: &str) -> Result<Vec<MergeConflictBlock>> {
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0usize;

    while i < lines.len() {
        if let Some(rest) = lines[i].strip_prefix("<<<<<<<") {
            let start_line = i;
            let ours_label = rest.trim().to_owned();
            let mut ours_lines = Vec::new();
            let mut base_lines: Option<Vec<String>> = None;
            let mut theirs_lines = Vec::new();
            let mut in_base = false;
            let mut in_theirs = false;
            let mut theirs_label = String::new();
            let mut closed = false;

            i += 1;
            while i < lines.len() {
                let line = lines[i];
                if line.starts_with("|||||||") && !in_theirs {
                    in_base = true;
                    base_lines = Some(Vec::new());
                } else if line.starts_with("=======") && !in_theirs {
                    in_base = false;
                    in_theirs = true;
                } else if let Some(t_rest) = line.strip_prefix(">>>>>>>") {
                    if in_theirs {
                        theirs_label = t_rest.trim().to_owned();
                        closed = true;
                        i += 1;
                        break;
                    }
                } else if in_theirs {
                    theirs_lines.push(line.to_owned());
                } else if in_base {
                    if let Some(ref mut base) = base_lines {
                        base.push(line.to_owned());
                    }
                } else {
                    ours_lines.push(line.to_owned());
                }
                i += 1;
            }

            if !closed {
                return Err(EditorCoreError::InvalidState(format!(
                    "unterminated merge conflict marker starting at line {}",
                    start_line + 1
                )));
            }

            blocks.push(MergeConflictBlock {
                start_line,
                end_line_exclusive: i,
                ours_label,
                theirs_label,
                ours_lines,
                base_lines,
                theirs_lines,
            });
        } else {
            i += 1;
        }
    }

    debug!(
        target: "editor_core",
        conflicts = blocks.len(),
        "parsed git merge conflict markers"
    );
    Ok(blocks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_diff3_conflict_and_applies_resolutions() -> Result<()> {
        let src = "fn a() {}\n<<<<<<< HEAD\nlet x = 1;\n||||||| base\nlet x = 0;\n=======\nlet x = 2;\n>>>>>>> feat\n";
        let blocks = parse_conflict_markers(src)?;
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].ours_label, "HEAD");
        assert_eq!(blocks[0].theirs_label, "feat");
        assert_eq!(blocks[0].base_lines, Some(vec!["let x = 0;".to_owned()]));
        assert_eq!(
            blocks[0].resolved_lines(ConflictResolution::AcceptIncoming),
            vec!["let x = 2;".to_owned()]
        );
        assert_eq!(
            blocks[0].resolved_lines(ConflictResolution::AcceptBoth),
            vec!["let x = 1;".to_owned(), "let x = 2;".to_owned()]
        );
        Ok(())
    }
}
