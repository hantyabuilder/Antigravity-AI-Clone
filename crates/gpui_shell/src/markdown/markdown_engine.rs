//! Lightweight CommonMark-subset Markdown parser producing GPU-layout-ready block and inline ASTs.

use serde::{Deserialize, Serialize};
use tracing::debug;

/// Inline formatting span parsed inside a paragraph, heading, or list item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InlineSpan {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Link { label: String, url: String },
}

/// Top-level structural Markdown block rendered by `gpui_shell`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MarkdownBlock {
    Heading { level: u8, spans: Vec<InlineSpan> },
    Paragraph { spans: Vec<InlineSpan> },
    BulletItem { spans: Vec<InlineSpan> },
    BlockQuote { spans: Vec<InlineSpan> },
    CodeBlock { language: String, code: String },
    HorizontalRule,
}

/// Stateless parser turning Markdown strings into structured blocks and inline spans.
#[derive(Debug, Default, Clone, Copy)]
pub struct MarkdownEngine;

impl MarkdownEngine {
    /// Creates a new [`MarkdownEngine`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Parses a Markdown document into ordered [`MarkdownBlock`] elements.
    #[must_use]
    pub fn parse(&self, source: &str) -> Vec<MarkdownBlock> {
        let mut blocks = Vec::new();
        let mut lines = source.lines().peekable();
        let mut para_buf: Vec<&str> = Vec::new();

        while let Some(raw_line) = lines.next() {
            let trimmed = raw_line.trim();

            if let Some(fence_rest) = trimmed.strip_prefix("```") {
                flush_paragraph(&mut para_buf, &mut blocks);
                let language = fence_rest.trim().to_owned();
                let mut code_lines = Vec::new();
                for inner in lines.by_ref() {
                    if inner.trim().starts_with("```") {
                        break;
                    }
                    code_lines.push(inner);
                }
                blocks.push(MarkdownBlock::CodeBlock {
                    language,
                    code: code_lines.join("\n"),
                });
                continue;
            }

            if trimmed.is_empty() {
                flush_paragraph(&mut para_buf, &mut blocks);
                continue;
            }

            if is_horizontal_rule(trimmed) {
                flush_paragraph(&mut para_buf, &mut blocks);
                blocks.push(MarkdownBlock::HorizontalRule);
                continue;
            }

            if let Some((level, heading_text)) = parse_heading(trimmed) {
                flush_paragraph(&mut para_buf, &mut blocks);
                blocks.push(MarkdownBlock::Heading {
                    level,
                    spans: parse_inline(heading_text),
                });
                continue;
            }

            if let Some(item_text) = trimmed
                .strip_prefix("- ")
                .or_else(|| trimmed.strip_prefix("* "))
            {
                flush_paragraph(&mut para_buf, &mut blocks);
                blocks.push(MarkdownBlock::BulletItem {
                    spans: parse_inline(item_text),
                });
                continue;
            }

            if let Some(quote_text) = trimmed.strip_prefix("> ") {
                flush_paragraph(&mut para_buf, &mut blocks);
                blocks.push(MarkdownBlock::BlockQuote {
                    spans: parse_inline(quote_text),
                });
                continue;
            }

            para_buf.push(trimmed);
        }

        flush_paragraph(&mut para_buf, &mut blocks);
        debug!(target: "gpui_shell", block_count = blocks.len(), "parsed markdown document");
        blocks
    }
}

fn flush_paragraph(buf: &mut Vec<&str>, blocks: &mut Vec<MarkdownBlock>) {
    if buf.is_empty() {
        return;
    }
    let joined = buf.join(" ");
    buf.clear();
    blocks.push(MarkdownBlock::Paragraph {
        spans: parse_inline(&joined),
    });
}

fn is_horizontal_rule(trimmed: &str) -> bool {
    matches!(trimmed, "---" | "***" | "___")
}

fn parse_heading(trimmed: &str) -> Option<(u8, &str)> {
    let hashes = trimmed.bytes().take_while(|&b| b == b'#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = trimmed.get(hashes..)?.strip_prefix(' ')?;
    let level = u8::try_from(hashes).unwrap_or(6);
    Some((level, rest.trim()))
}

/// Parses inline `` `code` ``, `**bold**`, `*italic*`, and `[label](url)` tokens.
#[must_use]
pub fn parse_inline(input: &str) -> Vec<InlineSpan> {
    let mut spans = Vec::new();
    let mut plain = String::new();
    let mut i = 0usize;

    while i < input.len() {
        let rest = &input[i..];

        if let Some(after_tick) = rest.strip_prefix('`') {
            if let Some(end) = after_tick.find('`') {
                flush_plain(&mut plain, &mut spans);
                spans.push(InlineSpan::Code(after_tick[..end].to_owned()));
                i += end + 2;
                continue;
            }
        }

        if let Some(after_bold) = rest.strip_prefix("**") {
            if let Some(end) = after_bold.find("**") {
                flush_plain(&mut plain, &mut spans);
                spans.push(InlineSpan::Bold(after_bold[..end].to_owned()));
                i += end + 4;
                continue;
            }
        }

        if let Some(after_bracket) = rest.strip_prefix('[') {
            if let Some(mid) = after_bracket.find("](") {
                let tail = &after_bracket[mid + 2..];
                if let Some(close) = tail.find(')') {
                    flush_plain(&mut plain, &mut spans);
                    spans.push(InlineSpan::Link {
                        label: after_bracket[..mid].to_owned(),
                        url: tail[..close].to_owned(),
                    });
                    i += mid + 2 + close + 1;
                    continue;
                }
            }
        }

        if let Some(after_star) = rest.strip_prefix('*') {
            if let Some(end) = after_star.find('*') {
                if end > 0 {
                    flush_plain(&mut plain, &mut spans);
                    spans.push(InlineSpan::Italic(after_star[..end].to_owned()));
                    i += end + 2;
                    continue;
                }
            }
        }

        if let Some(ch) = rest.chars().next() {
            plain.push(ch);
            i += ch.len_utf8();
        } else {
            break;
        }
    }

    flush_plain(&mut plain, &mut spans);
    spans
}

fn flush_plain(plain: &mut String, spans: &mut Vec<InlineSpan>) {
    if !plain.is_empty() {
        spans.push(InlineSpan::Text(std::mem::take(plain)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_blocks_fences_and_inline_spans() {
        let md = "\
# Plan

Use **bold**, `code`, and [docs](https://example.com).

- First item
- Second item

```rust
fn ok() {}
```
";
        let blocks = MarkdownEngine::new().parse(md);
        assert_eq!(blocks.len(), 5);
        assert!(matches!(blocks[0], MarkdownBlock::Heading { level: 1, .. }));
        if let MarkdownBlock::Paragraph { ref spans } = blocks[1] {
            assert!(spans.contains(&InlineSpan::Bold("bold".to_owned())));
            assert!(spans.contains(&InlineSpan::Code("code".to_owned())));
            assert!(spans.contains(&InlineSpan::Link {
                label: "docs".to_owned(),
                url: "https://example.com".to_owned(),
            }));
        } else {
            panic!("expected paragraph block");
        }
        assert!(matches!(blocks[4], MarkdownBlock::CodeBlock { .. }));
    }
}
