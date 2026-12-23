//! Module `gpui_shell::markdown::markdown_types`.
//!
//! Domain responsibility: rich CommonMark + GFM inline run styles, table/list/code
//! block AST schemas, clickable link/file-reference targets, and typography scale
//! budgets used by Artifact Viewer and chat streams.

use serde::{Deserialize, Serialize};

use crate::error::{GpuiShellError, Result};

/// Inline text span formatting flags inside a rendered Markdown paragraph or heading.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct InlineStyle {
    pub bold: bool,
    pub italic: bool,
    pub strikethrough: bool,
    pub code: bool,
    pub link_target: Option<String>,
}

/// Styled inline segment inside a paragraph, list item, or table cell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownSpan {
    pub text: String,
    pub style: InlineStyle,
}

impl MarkdownSpan {
    /// Creates an unstyled plain-text span.
    #[must_use]
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: InlineStyle::default(),
        }
    }
}

/// Column text alignment parsed from GFM pipe-table separator rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TableAlignment {
    #[default]
    Left,
    Center,
    Right,
}

/// Structured GFM table node with header cells and aligned body rows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownTable {
    pub headers: Vec<Vec<MarkdownSpan>>,
    pub alignments: Vec<TableAlignment>,
    pub rows: Vec<Vec<Vec<MarkdownSpan>>>,
}

impl MarkdownTable {
    /// Validates consistent column counts across alignments and body rows.
    pub fn validate(&self) -> Result<()> {
        let cols = self.headers.len();
        if cols == 0 {
            return Err(GpuiShellError::InvalidState(
                "markdown table must define at least one header column".to_owned(),
            ));
        }
        if !self.alignments.is_empty() && self.alignments.len() != cols {
            return Err(GpuiShellError::InvalidState(
                "markdown table alignments length must match headers length".to_owned(),
            ));
        }
        for (idx, row) in self.rows.iter().enumerate() {
            if row.len() != cols {
                return Err(GpuiShellError::InvalidState(format!(
                    "markdown table row {idx} has {} cells, expected {cols}",
                    row.len()
                )));
            }
        }
        Ok(())
    }
}

/// Semantic AST node produced by the GPUI Markdown parser.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarkdownNode {
    Heading {
        level: u8,
        spans: Vec<MarkdownSpan>,
        anchor_slug: String,
    },
    Paragraph {
        spans: Vec<MarkdownSpan>,
    },
    CodeBlock {
        language: Option<String>,
        code: String,
        source_line: usize,
    },
    BlockQuote {
        nodes: Vec<MarkdownNode>,
    },
    BulletList {
        ordered: bool,
        items: Vec<Vec<MarkdownSpan>>,
    },
    Table(MarkdownTable),
    ThematicBreak,
}

/// Clickable link or workspace file-line target extracted for navigation hooks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkdownLinkRef {
    pub label: String,
    pub destination: String,
    pub is_workspace_file: bool,
    pub line_hint: Option<usize>,
}

/// Complete parsed Markdown document with extracted headings and link targets.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ParsedMarkdownDoc {
    pub nodes: Vec<MarkdownNode>,
    pub links: Vec<MarkdownLinkRef>,
    pub word_count: usize,
}

impl ParsedMarkdownDoc {
    /// Generates a lowercase ASCII anchor slug from heading text (`My Step 1` -> `my-step-1`).
    #[must_use]
    pub fn heading_slug(text: &str) -> String {
        let mut slug = String::new();
        let mut prev_dash = false;
        for ch in text.chars() {
            if ch.is_ascii_alphanumeric() {
                slug.push(ch.to_ascii_lowercase());
                prev_dash = false;
            } else if !prev_dash && !slug.is_empty() {
                slug.push('-');
                prev_dash = true;
            }
        }
        while slug.ends_with('-') {
            slug.pop();
        }
        slug
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_tables_and_generates_anchor_slugs() -> Result<()> {
        assert_eq!(
            ParsedMarkdownDoc::heading_slug("Phase 2: GPUI Shader Pipeline!"),
            "phase-2-gpui-shader-pipeline"
        );

        let table = MarkdownTable {
            headers: vec![
                vec![MarkdownSpan::plain("Crate")],
                vec![MarkdownSpan::plain("Status")],
            ],
            alignments: vec![TableAlignment::Left, TableAlignment::Center],
            rows: vec![vec![
                vec![MarkdownSpan::plain("gpui_shell")],
                vec![MarkdownSpan::plain("ready")],
            ]],
        };
        table.validate()?;

        let bad_table = MarkdownTable {
            rows: vec![vec![vec![MarkdownSpan::plain("only_one_cell")]]],
            ..table
        };
        assert!(bad_table.validate().is_err());
        Ok(())
    }
}
