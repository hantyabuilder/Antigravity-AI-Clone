//! Syntax-boundary semantic code chunker producing retrieval-ready [`CodeChunk`] slices.

use serde::{Deserialize, Serialize};
use tracing::debug;

use crate::error::{CodebaseIntelligenceError, Result};

/// Sizing and overlap constraints applied during semantic chunking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChunkConfig {
    /// Soft maximum character budget per emitted chunk.
    pub max_chars: usize,
    /// Minimum chunk size before merging adjacent small fragments.
    pub min_chars: usize,
    /// Trailing lines overlapped when subdividing an oversized declaration.
    pub overlap_lines: usize,
}

impl Default for ChunkConfig {
    fn default() -> Self {
        Self {
            max_chars: 1_800,
            min_chars: 160,
            overlap_lines: 3,
        }
    }
}

/// Syntactic category inferred for an extracted code chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChunkKind {
    Function,
    TypeDef,
    ImplBlock,
    ModuleHeader,
    Block,
}

/// Content-addressed code chunk indexed by BM25 and vector retrieval pipelines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CodeChunk {
    pub id: String,
    pub file_path: String,
    /// 1-based inclusive start line number.
    pub start_line: usize,
    /// 1-based inclusive end line number.
    pub end_line: usize,
    pub symbol_hint: Option<String>,
    pub kind: ChunkKind,
    pub content: String,
    pub estimated_tokens: usize,
}

/// Balanced-brace and declaration-boundary chunker compatible with Rust, TS, JS, Go, and Python.
#[derive(Debug, Clone)]
pub struct AstChunkerEngine {
    config: ChunkConfig,
}

impl AstChunkerEngine {
    /// Validates configuration parameters and creates a new chunker instance.
    pub fn new(config: ChunkConfig) -> Result<Self> {
        if config.max_chars == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "chunk max_chars must be greater than zero".to_owned(),
            ));
        }
        if config.min_chars > config.max_chars {
            return Err(CodebaseIntelligenceError::InvalidState(
                "chunk min_chars cannot exceed max_chars".to_owned(),
            ));
        }
        Ok(Self { config })
    }

    /// Splits `source` into semantic chunks respecting top-level declaration boundaries.
    #[must_use]
    pub fn chunk_file(&self, file_path: &str, source: &str) -> Vec<CodeChunk> {
        if source.trim().is_empty() {
            return Vec::new();
        }

        let lines: Vec<&str> = source.lines().collect();
        let segments = self.detect_segments(&lines);
        let mut chunks: Vec<CodeChunk> = Vec::new();

        for (seg_start, seg_end, kind, symbol_hint) in segments {
            let text = lines[seg_start..=seg_end].join("\n");
            if text.len() <= self.config.max_chars {
                chunks.push(self.build_chunk(
                    file_path,
                    seg_start,
                    seg_end,
                    kind,
                    symbol_hint,
                    text,
                ));
            } else {
                let sub = self.split_oversized(file_path, &lines, seg_start, seg_end, kind, symbol_hint);
                chunks.extend(sub);
            }
        }

        let merged = self.merge_tiny_chunks(chunks);
        debug!(
            target: "codebase_intelligence",
            file = file_path,
            chunk_count = merged.len(),
            "chunked source file"
        );
        merged
    }

    fn detect_segments(&self, lines: &[&str]) -> Vec<(usize, usize, ChunkKind, Option<String>)> {
        let mut segments = Vec::new();
        let mut brace_depth: i32 = 0;
        let mut start = 0usize;
        let mut current_kind = ChunkKind::ModuleHeader;
        let mut current_symbol: Option<String> = None;

        for (idx, line) in lines.iter().enumerate() {
            let trimmed = line.trim();
            if brace_depth == 0 && idx > start {
                if let Some((kind, sym)) = classify_declaration(trimmed) {
                    if has_content(&lines[start..idx]) {
                        segments.push((start, idx - 1, current_kind, current_symbol.take()));
                    }
                    start = idx;
                    current_kind = kind;
                    current_symbol = sym;
                }
            } else if brace_depth == 0 && idx == start && current_symbol.is_none() {
                if let Some((kind, sym)) = classify_declaration(trimmed) {
                    current_kind = kind;
                    current_symbol = sym;
                }
            }

            brace_depth = brace_depth.saturating_add(net_brace_delta(trimmed));
            if brace_depth < 0 {
                brace_depth = 0;
            }
        }

        if start < lines.len() && has_content(&lines[start..]) {
            segments.push((start, lines.len() - 1, current_kind, current_symbol));
        }
        segments
    }

    fn split_oversized(
        &self,
        file_path: &str,
        lines: &[&str],
        seg_start: usize,
        seg_end: usize,
        kind: ChunkKind,
        symbol_hint: Option<String>,
    ) -> Vec<CodeChunk> {
        let mut out = Vec::new();
        let mut cur = seg_start;

        while cur <= seg_end {
            let mut end = cur;
            let mut size = 0usize;
            while end <= seg_end {
                let line_len = lines[end].len().saturating_add(1);
                if end > cur && size.saturating_add(line_len) > self.config.max_chars {
                    break;
                }
                size = size.saturating_add(line_len);
                end = end.saturating_add(1);
            }
            let inclusive_end = end.saturating_sub(1).max(cur);
            let content = lines[cur..=inclusive_end].join("\n");
            out.push(self.build_chunk(
                file_path,
                cur,
                inclusive_end,
                kind,
                symbol_hint.clone(),
                content,
            ));

            if inclusive_end >= seg_end {
                break;
            }
            let next_start = inclusive_end
                .saturating_add(1)
                .saturating_sub(self.config.overlap_lines);
            cur = if next_start <= cur {
                inclusive_end.saturating_add(1)
            } else {
                next_start
            };
        }

        out
    }

    fn merge_tiny_chunks(&self, chunks: Vec<CodeChunk>) -> Vec<CodeChunk> {
        if chunks.len() <= 1 {
            return chunks;
        }
        let mut merged: Vec<CodeChunk> = Vec::with_capacity(chunks.len());
        for chunk in chunks {
            if let Some(prev) = merged.last_mut() {
                let combined_len = prev.content.len().saturating_add(1).saturating_add(chunk.content.len());
                if prev.content.len() < self.config.min_chars && combined_len <= self.config.max_chars {
                    prev.content.push('\n');
                    prev.content.push_str(&chunk.content);
                    prev.end_line = chunk.end_line;
                    if prev.symbol_hint.is_none() {
                        prev.symbol_hint = chunk.symbol_hint;
                    }
                    prev.estimated_tokens = estimate_tokens(&prev.content);
                    prev.id = format!(
                        "{}:{}-{}",
                        prev.file_path, prev.start_line, prev.end_line
                    );
                    continue;
                }
            }
            merged.push(chunk);
        }
        merged
    }

    fn build_chunk(
        &self,
        file_path: &str,
        start_zero: usize,
        end_zero: usize,
        kind: ChunkKind,
        symbol_hint: Option<String>,
        content: String,
    ) -> CodeChunk {
        let start_line = start_zero.saturating_add(1);
        let end_line = end_zero.saturating_add(1);
        let estimated_tokens = estimate_tokens(&content);
        CodeChunk {
            id: format!("{file_path}:{start_line}-{end_line}"),
            file_path: file_path.to_owned(),
            start_line,
            end_line,
            symbol_hint,
            kind,
            content,
            estimated_tokens,
        }
    }
}

fn has_content(lines: &[&str]) -> bool {
    lines.iter().any(|l| !l.trim().is_empty())
}

fn estimate_tokens(text: &str) -> usize {
    text.len().div_ceil(4)
}

fn net_brace_delta(trimmed: &str) -> i32 {
    if trimmed.starts_with("//") || trimmed.starts_with('#') {
        return 0;
    }
    let mut delta: i32 = 0;
    let mut in_string = false;
    let mut prev = '\0';
    for ch in trimmed.chars() {
        if ch == '"' && prev != '\\' {
            in_string = !in_string;
        } else if !in_string {
            if ch == '{' {
                delta = delta.saturating_add(1);
            } else if ch == '}' {
                delta = delta.saturating_sub(1);
            }
        }
        prev = ch;
    }
    delta
}

fn classify_declaration(trimmed: &str) -> Option<(ChunkKind, Option<String>)> {
    let cleaned = trimmed
        .strip_prefix("pub(crate) ")
        .or_else(|| trimmed.strip_prefix("pub "))
        .or_else(|| trimmed.strip_prefix("export "))
        .or_else(|| trimmed.strip_prefix("async "))
        .unwrap_or(trimmed);

    if let Some(rest) = cleaned
        .strip_prefix("fn ")
        .or_else(|| cleaned.strip_prefix("function "))
        .or_else(|| cleaned.strip_prefix("def "))
        .or_else(|| cleaned.strip_prefix("func "))
    {
        return Some((ChunkKind::Function, extract_ident(rest)));
    }
    if let Some(rest) = cleaned
        .strip_prefix("struct ")
        .or_else(|| cleaned.strip_prefix("enum "))
        .or_else(|| cleaned.strip_prefix("trait "))
        .or_else(|| cleaned.strip_prefix("interface "))
        .or_else(|| cleaned.strip_prefix("class "))
    {
        return Some((ChunkKind::TypeDef, extract_ident(rest)));
    }
    if let Some(rest) = cleaned.strip_prefix("impl ") {
        return Some((ChunkKind::ImplBlock, extract_ident(rest)));
    }
    None
}

fn extract_ident(rest: &str) -> Option<String> {
    let ident: String = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if ident.is_empty() {
        None
    } else {
        Some(ident)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_top_level_declarations_with_symbol_hints() -> Result<()> {
        let src = "\
use std::fmt;

pub struct Point {
    pub x: i32,
    pub y: i32,
}

pub fn distance(a: Point, b: Point) -> i32 {
    (a.x - b.x).abs() + (a.y - b.y).abs()
}
";
        let chunker = AstChunkerEngine::new(ChunkConfig {
            max_chars: 160,
            min_chars: 10,
            overlap_lines: 1,
        })?;
        let chunks = chunker.chunk_file("src/geom.rs", src);
        assert!(chunks.len() >= 2);
        assert!(chunks.iter().any(|c| c.symbol_hint.as_deref() == Some("Point")));
        assert!(chunks.iter().any(|c| c.symbol_hint.as_deref() == Some("distance")));
        Ok(())
    }
}
