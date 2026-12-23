//! Module `codebase_intelligence::ast_chunker::ast_chunker_types`.
//!
//! Domain responsibility: language classification, AST chunk metadata summaries,
//! batch chunking diagnostics, and token-estimation constants for `ast_chunker`.

use serde::{Deserialize, Serialize};

use crate::ast_chunker::ast_chunker_engine::{ChunkKind, CodeChunk};
use crate::error::{CodebaseIntelligenceError, Result};

/// Source language recognized by the syntax-boundary chunker.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChunkLanguage {
    Rust,
    TypeScript,
    JavaScript,
    Python,
    Go,
    Markdown,
    Unknown,
}

impl ChunkLanguage {
    /// Infers source language from a file extension or path.
    #[must_use]
    pub fn from_path(path: &str) -> Self {
        let lower = path.to_ascii_lowercase();
        if lower.ends_with(".rs") {
            Self::Rust
        } else if lower.ends_with(".ts") || lower.ends_with(".tsx") {
            Self::TypeScript
        } else if lower.ends_with(".js") || lower.ends_with(".jsx") || lower.ends_with(".mjs") {
            Self::JavaScript
        } else if lower.ends_with(".py") {
            Self::Python
        } else if lower.ends_with(".go") {
            Self::Go
        } else if lower.ends_with(".md") || lower.ends_with(".mdx") {
            Self::Markdown
        } else {
            Self::Unknown
        }
    }
}

/// Telemetry emitted after chunking a single source file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileChunkReport {
    pub file_path: String,
    pub language: ChunkLanguage,
    pub chunk_count: usize,
    pub total_estimated_tokens: usize,
    pub largest_chunk_chars: usize,
}

impl FileChunkReport {
    /// Summarizes a completed slice of [`CodeChunk`] values for `file_path`.
    #[must_use]
    pub fn from_chunks(file_path: impl Into<String>, chunks: &[CodeChunk]) -> Self {
        let path = file_path.into();
        let language = ChunkLanguage::from_path(&path);
        let total_estimated_tokens = chunks.iter().map(|c| c.estimated_tokens).sum();
        let largest_chunk_chars = chunks.iter().map(|c| c.content.len()).max().unwrap_or(0);
        Self {
            file_path: path,
            language,
            chunk_count: chunks.len(),
            total_estimated_tokens,
            largest_chunk_chars,
        }
    }
}

/// Retrieval priority weight applied to different syntactic [`ChunkKind`] categories.
#[must_use]
pub const fn kind_priority_weight(kind: ChunkKind) -> f32 {
    match kind {
        ChunkKind::TypeDef => 1.25,
        ChunkKind::Function => 1.15,
        ChunkKind::ImplBlock => 1.05,
        ChunkKind::ModuleHeader => 1.0,
        ChunkKind::Block => 0.9,
    }
}

/// Validates that a batch of chunks satisfies monotonically increasing line ranges.
pub fn validate_chunk_sequence(chunks: &[CodeChunk]) -> Result<()> {
    let mut prev_start = 0usize;
    for chunk in chunks {
        if chunk.start_line == 0 || chunk.end_line < chunk.start_line {
            return Err(CodebaseIntelligenceError::InvalidState(format!(
                "invalid chunk line span {}..={} in {}",
                chunk.start_line, chunk.end_line, chunk.file_path
            )));
        }
        if chunk.start_line < prev_start {
            return Err(CodebaseIntelligenceError::InvalidState(format!(
                "chunks out of order at line {} in {}",
                chunk.start_line, chunk.file_path
            )));
        }
        prev_start = chunk.start_line;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_languages_and_validates_chunk_reports() -> Result<()> {
        assert_eq!(ChunkLanguage::from_path("src/main.rs"), ChunkLanguage::Rust);
        assert_eq!(
            ChunkLanguage::from_path("web/App.tsx"),
            ChunkLanguage::TypeScript
        );
        let chunks = vec![CodeChunk {
            id: "c1".to_owned(),
            file_path: "src/main.rs".to_owned(),
            start_line: 1,
            end_line: 12,
            symbol_hint: Some("main".to_owned()),
            kind: ChunkKind::Function,
            content: "fn main() {}".to_owned(),
            estimated_tokens: 4,
        }];
        validate_chunk_sequence(&chunks)?;
        let report = FileChunkReport::from_chunks("src/main.rs", &chunks);
        assert_eq!(report.chunk_count, 1);
        assert_eq!(report.largest_chunk_chars, 12);
        Ok(())
    }
}
