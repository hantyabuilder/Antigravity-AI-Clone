//! Per-language symbol extraction rules feeding `SymbolGraphEngine` and `RepoMapEngine`.

use std::path::Path;

use serde::{Deserialize, Serialize};
use tracing::debug;

/// Supported source languages for cross-language intelligence extraction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LanguageId {
    Rust,
    TypeScript,
    JavaScript,
    Python,
    Go,
}

/// Broad symbol flavor extracted by lightweight lexical rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ExtractedKind {
    Function,
    TypeDef,
    TraitOrInterface,
    Module,
}

/// Lightweight declaration record extracted from a single source line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedSymbol {
    pub name: String,
    pub kind: ExtractedKind,
    /// 1-based line number within the file.
    pub line: usize,
    pub language: LanguageId,
}

/// Language detector and fast line-oriented symbol extractor for multi-language repos.
#[derive(Debug, Default, Clone, Copy)]
pub struct LanguagesEngine;

impl LanguagesEngine {
    /// Creates a new [`LanguagesEngine`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Identifies the language corresponding to `path`'s extension.
    #[must_use]
    pub fn detect(&self, path: &Path) -> Option<LanguageId> {
        let ext = path.extension()?.to_str()?.to_lowercase();
        match ext.as_str() {
            "rs" => Some(LanguageId::Rust),
            "ts" | "tsx" | "mts" | "cts" => Some(LanguageId::TypeScript),
            "js" | "jsx" | "mjs" | "cjs" => Some(LanguageId::JavaScript),
            "py" | "pyi" => Some(LanguageId::Python),
            "go" => Some(LanguageId::Go),
            _ => None,
        }
    }

    /// Extracts top-level declarations from `source` according to `language` syntax rules.
    #[must_use]
    pub fn extract_symbols(&self, language: LanguageId, source: &str) -> Vec<ExtractedSymbol> {
        let mut out = Vec::new();
        for (idx, raw) in source.lines().enumerate() {
            let trimmed = raw.trim();
            if is_comment_line(language, trimmed) {
                continue;
            }
            if let Some((kind, name)) = match language {
                LanguageId::Rust => extract_rust(trimmed),
                LanguageId::TypeScript | LanguageId::JavaScript => extract_ts_js(trimmed),
                LanguageId::Python => extract_python(raw),
                LanguageId::Go => extract_go(trimmed),
            } {
                out.push(ExtractedSymbol {
                    name,
                    kind,
                    line: idx.saturating_add(1),
                    language,
                });
            }
        }
        debug!(
            target: "codebase_intelligence",
            ?language,
            count = out.len(),
            "extracted language symbols"
        );
        out
    }
}

fn is_comment_line(lang: LanguageId, trimmed: &str) -> bool {
    match lang {
        LanguageId::Python => trimmed.starts_with('#'),
        _ => trimmed.starts_with("//") || trimmed.starts_with("/*") || trimmed.starts_with('*'),
    }
}

fn extract_rust(trimmed: &str) -> Option<(ExtractedKind, String)> {
    let mut s = trimmed;
    for prefix in ["pub(crate) ", "pub(super) ", "pub ", "async ", "unsafe ", "const "] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest;
        }
    }
    if let Some(rest) = s.strip_prefix("fn ") {
        return Some((ExtractedKind::Function, read_ident(rest)?));
    }
    if let Some(rest) = s.strip_prefix("struct ").or_else(|| s.strip_prefix("enum ")) {
        return Some((ExtractedKind::TypeDef, read_ident(rest)?));
    }
    if let Some(rest) = s.strip_prefix("trait ") {
        return Some((ExtractedKind::TraitOrInterface, read_ident(rest)?));
    }
    if let Some(rest) = s.strip_prefix("mod ") {
        return Some((ExtractedKind::Module, read_ident(rest)?));
    }
    None
}

fn extract_ts_js(trimmed: &str) -> Option<(ExtractedKind, String)> {
    let mut s = trimmed;
    for prefix in ["export ", "default ", "async ", "declare "] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest;
        }
    }
    if let Some(rest) = s.strip_prefix("function ") {
        return Some((ExtractedKind::Function, read_ident(rest)?));
    }
    if let Some(rest) = s.strip_prefix("class ").or_else(|| s.strip_prefix("type ")) {
        return Some((ExtractedKind::TypeDef, read_ident(rest)?));
    }
    if let Some(rest) = s.strip_prefix("interface ") {
        return Some((ExtractedKind::TraitOrInterface, read_ident(rest)?));
    }
    None
}

fn extract_python(raw: &str) -> Option<(ExtractedKind, String)> {
    // Only extract top-level declarations (column 0).
    if raw.starts_with(' ') || raw.starts_with('\t') {
        return None;
    }
    let s = raw.strip_prefix("async ").unwrap_or(raw);
    if let Some(rest) = s.strip_prefix("def ") {
        return Some((ExtractedKind::Function, read_ident(rest)?));
    }
    if let Some(rest) = s.strip_prefix("class ") {
        return Some((ExtractedKind::TypeDef, read_ident(rest)?));
    }
    None
}

fn extract_go(trimmed: &str) -> Option<(ExtractedKind, String)> {
    if let Some(rest) = trimmed.strip_prefix("func ") {
        // Handle method receiver syntax: `func (r *Repo) Status()`.
        let after_recv = if rest.starts_with('(') {
            rest.split_once(')')?.1.trim()
        } else {
            rest
        };
        return Some((ExtractedKind::Function, read_ident(after_recv)?));
    }
    if let Some(rest) = trimmed.strip_prefix("type ") {
        let name = read_ident(rest)?;
        let kind = if rest.contains("interface") {
            ExtractedKind::TraitOrInterface
        } else {
            ExtractedKind::TypeDef
        };
        return Some((kind, name));
    }
    None
}

fn read_ident(rest: &str) -> Option<String> {
    let ident: String = rest
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if ident.is_empty() { None } else { Some(ident) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_symbols_across_rust_ts_python_and_go() {
        let engine = LanguagesEngine::new();
        assert_eq!(engine.detect(Path::new("lib.rs")), Some(LanguageId::Rust));
        assert_eq!(engine.detect(Path::new("app.tsx")), Some(LanguageId::TypeScript));
        assert_eq!(engine.detect(Path::new("main.py")), Some(LanguageId::Python));
        assert_eq!(engine.detect(Path::new("srv.go")), Some(LanguageId::Go));

        let rs = engine.extract_symbols(LanguageId::Rust, "pub struct Buf {}\npub async fn read() {}\n");
        assert_eq!(rs.len(), 2);
        assert_eq!(rs[0].name, "Buf");
        assert_eq!(rs[1].name, "read");

        let ts = engine.extract_symbols(LanguageId::TypeScript, "export interface User {}\nexport function load() {}\n");
        assert_eq!(ts.len(), 2);

        let py = engine.extract_symbols(LanguageId::Python, "class App:\n    def inner(self): pass\ndef run(): pass\n");
        assert_eq!(py.len(), 2);
        assert_eq!(py[1].name, "run");

        let go = engine.extract_symbols(LanguageId::Go, "func (s *Srv) Start() {}\ntype Handler interface {}\n");
        assert_eq!(go.len(), 2);
        assert_eq!(go[0].name, "Start");
        assert_eq!(go[1].kind, ExtractedKind::TraitOrInterface);
    }
}
