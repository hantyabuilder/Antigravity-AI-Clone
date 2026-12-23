//! Module `codebase_intelligence::ast_chunker::ast_chunker_config`.
//!
//! Domain responsibility: Tree-sitter syntax-node splitting budgets, minimum/max
//! character bounds per chunk, and doc-comment attachment settings.

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};

/// Splitting parameters guiding Tree-sitter AST-aware code chunk extraction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct AstChunkerConfig {
    pub target_chunk_chars: usize,
    pub max_chunk_chars: usize,
    pub min_chunk_chars: usize,
    pub include_leading_doc_comments: bool,
    pub include_import_header_context: bool,
}

impl Default for AstChunkerConfig {
    fn default() -> Self {
        Self {
            target_chunk_chars: 1_200,
            max_chunk_chars: 2_400,
            min_chunk_chars: 120,
            include_leading_doc_comments: true,
            include_import_header_context: true,
        }
    }
}

impl AstChunkerConfig {
    /// Validates monotonic ordering `0 < min_chunk_chars <= target_chunk_chars <= max_chunk_chars`.
    pub fn validate(&self) -> Result<()> {
        if self.min_chunk_chars == 0
            || self.min_chunk_chars > self.target_chunk_chars
            || self.target_chunk_chars > self.max_chunk_chars
        {
            return Err(CodebaseIntelligenceError::InvalidState(
                "AST chunker sizes must satisfy 0 < min <= target <= max".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_ast_chunker_size_ordering() -> Result<()> {
        AstChunkerConfig::default().validate()?;
        let inverted = AstChunkerConfig {
            min_chunk_chars: 3_000,
            ..AstChunkerConfig::default()
        };
        assert!(inverted.validate().is_err());
        Ok(())
    }
}
