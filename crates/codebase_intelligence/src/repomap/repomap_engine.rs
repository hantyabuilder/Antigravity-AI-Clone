//! Token-budgeted RepoMap compressor grouping PageRank-scored symbols by file.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

use crate::error::{CodebaseIntelligenceError, Result};
use crate::pagerank::pagerank_engine::RankedSymbol;

/// Extracted symbol signature eligible to appear inside a compressed RepoMap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SymbolDefinition {
    pub symbol_id: String,
    pub file_path: String,
    pub signature: String,
    pub line: usize,
}

/// Output produced by [`RepoMapEngine::compress`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RepoMapOutput {
    pub markdown: String,
    pub included_symbols: usize,
    pub included_files: usize,
    pub estimated_tokens: usize,
}

/// Compresses large codebases into token-bounded structural maps for agent context.
#[derive(Debug, Clone, Copy)]
pub struct RepoMapEngine {
    max_tokens: usize,
    chars_per_token: usize,
}

impl Default for RepoMapEngine {
    fn default() -> Self {
        Self {
            max_tokens: 2_048,
            chars_per_token: 4,
        }
    }
}

impl RepoMapEngine {
    /// Creates a new compressor capped strictly at `max_tokens`.
    pub fn new(max_tokens: usize, chars_per_token: usize) -> Result<Self> {
        if max_tokens == 0 {
            return Err(CodebaseIntelligenceError::InvalidState(
                "RepoMap max_tokens must be greater than zero".to_owned(),
            ));
        }
        Ok(Self {
            max_tokens,
            chars_per_token: chars_per_token.max(1),
        })
    }

    /// Selects highest-ranked definitions fitting within the token budget and groups them by file.
    #[must_use]
    pub fn compress(
        &self,
        ranked: &[RankedSymbol],
        definitions: &[SymbolDefinition],
    ) -> RepoMapOutput {
        let def_map: BTreeMap<&str, &SymbolDefinition> = definitions
            .iter()
            .map(|d| (d.symbol_id.as_str(), d))
            .collect();

        let char_budget = self.max_tokens.saturating_mul(self.chars_per_token);
        let mut grouped: BTreeMap<&str, Vec<&SymbolDefinition>> = BTreeMap::new();
        let mut used_chars = 0usize;
        let mut included_symbols = 0usize;

        for item in ranked {
            let Some(def) = def_map.get(item.symbol_id.as_str()) else {
                continue;
            };
            let file_header_cost = if grouped.contains_key(def.file_path.as_str()) {
                0
            } else {
                def.file_path.len().saturating_add(4)
            };
            let line_cost = def.signature.len().saturating_add(14);
            let total_cost = file_header_cost.saturating_add(line_cost);

            if used_chars.saturating_add(total_cost) > char_budget {
                continue;
            }
            used_chars = used_chars.saturating_add(total_cost);
            included_symbols = included_symbols.saturating_add(1);
            grouped
                .entry(def.file_path.as_str())
                .or_default()
                .push(*def);
        }

        let mut markdown = String::with_capacity(used_chars);
        for (file_path, mut defs) in grouped.clone() {
            defs.sort_by_key(|d| d.line);
            let _ = writeln!(markdown, "{file_path}:");
            for def in defs {
                let _ = writeln!(markdown, "  L{}: {}", def.line, def.signature.trim());
            }
        }

        let estimated_tokens = markdown.len().div_ceil(self.chars_per_token);
        RepoMapOutput {
            markdown,
            included_symbols,
            included_files: grouped.len(),
            estimated_tokens,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_token_budget_and_prioritizes_highest_ranked_symbols() -> Result<()> {
        let engine = RepoMapEngine::new(30, 4)?;
        let ranked = vec![
            RankedSymbol { symbol_id: "s1".to_owned(), score: 0.6 },
            RankedSymbol { symbol_id: "s2".to_owned(), score: 0.3 },
            RankedSymbol { symbol_id: "s3".to_owned(), score: 0.1 },
        ];
        let defs = vec![
            SymbolDefinition {
                symbol_id: "s1".to_owned(),
                file_path: "src/rope.rs".to_owned(),
                signature: "pub struct RopeBuffer".to_owned(),
                line: 12,
            },
            SymbolDefinition {
                symbol_id: "s2".to_owned(),
                file_path: "src/diff.rs".to_owned(),
                signature: "pub struct HistogramDiff".to_owned(),
                line: 20,
            },
            SymbolDefinition {
                symbol_id: "s3".to_owned(),
                file_path: "src/very_long_module_name_overflow.rs".to_owned(),
                signature: "pub fn extremely_long_signature_that_exceeds_remaining_token_budget()".to_owned(),
                line: 99,
            },
        ];

        let out = engine.compress(&ranked, &defs);
        assert!(out.estimated_tokens <= 30);
        assert!(out.markdown.contains("RopeBuffer"));
        assert!(!out.markdown.contains("extremely_long_signature"));
        Ok(())
    }
}
