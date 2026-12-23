//! Module `codebase_intelligence::languages::languages_types`.
//!
//! Domain responsibility: canonical programming language identifiers, extension
//! and filename detection, comment delimiters, and Tree-sitter grammar capability
//! flags across indexed repositories.

use serde::{Deserialize, Serialize};

/// Supported first-class languages parsed by the workspace symbol analyzer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SupportedLanguage {
    Rust,
    TypeScript,
    JavaScript,
    Python,
    Go,
    Toml,
    Json,
    Markdown,
    Shell,
    Sql,
}

/// Static capability profile describing comment syntax and AST grammar metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageProfile {
    pub language: SupportedLanguage,
    pub display_name: &'static str,
    pub line_comment: Option<&'static str>,
    pub tree_sitter_grammar: &'static str,
    pub supports_symbol_graph: bool,
}

impl SupportedLanguage {
    /// Detects [`SupportedLanguage`] from a file path or basename extension.
    #[must_use]
    pub fn from_path(path: &str) -> Option<Self> {
        let filename = path.rsplit(['/', '\\']).next().unwrap_or(path);
        if filename.eq_ignore_ascii_case("Cargo.toml") {
            return Some(Self::Toml);
        }
        let ext = filename.rsplit_once('.')?.1.to_ascii_lowercase();
        match ext.as_str() {
            "rs" => Some(Self::Rust),
            "ts" | "tsx" | "mts" | "cts" => Some(Self::TypeScript),
            "js" | "jsx" | "mjs" | "cjs" => Some(Self::JavaScript),
            "py" | "pyi" => Some(Self::Python),
            "go" => Some(Self::Go),
            "toml" => Some(Self::Toml),
            "json" | "jsonc" => Some(Self::Json),
            "md" | "mdx" => Some(Self::Markdown),
            "sh" | "bash" | "zsh" => Some(Self::Shell),
            "sql" => Some(Self::Sql),
            _ => None,
        }
    }

    /// Returns static syntax and grammar capability flags for this language.
    #[must_use]
    pub const fn profile(self) -> LanguageProfile {
        match self {
            Self::Rust => LanguageProfile {
                language: self,
                display_name: "Rust",
                line_comment: Some("//"),
                tree_sitter_grammar: "tree-sitter-rust",
                supports_symbol_graph: true,
            },
            Self::TypeScript => LanguageProfile {
                language: self,
                display_name: "TypeScript",
                line_comment: Some("//"),
                tree_sitter_grammar: "tree-sitter-typescript",
                supports_symbol_graph: true,
            },
            Self::JavaScript => LanguageProfile {
                language: self,
                display_name: "JavaScript",
                line_comment: Some("//"),
                tree_sitter_grammar: "tree-sitter-javascript",
                supports_symbol_graph: true,
            },
            Self::Python => LanguageProfile {
                language: self,
                display_name: "Python",
                line_comment: Some("#"),
                tree_sitter_grammar: "tree-sitter-python",
                supports_symbol_graph: true,
            },
            Self::Go => LanguageProfile {
                language: self,
                display_name: "Go",
                line_comment: Some("//"),
                tree_sitter_grammar: "tree-sitter-go",
                supports_symbol_graph: true,
            },
            Self::Toml => LanguageProfile {
                language: self,
                display_name: "TOML",
                line_comment: Some("#"),
                tree_sitter_grammar: "tree-sitter-toml",
                supports_symbol_graph: false,
            },
            Self::Json => LanguageProfile {
                language: self,
                display_name: "JSON",
                line_comment: None,
                tree_sitter_grammar: "tree-sitter-json",
                supports_symbol_graph: false,
            },
            Self::Markdown => LanguageProfile {
                language: self,
                display_name: "Markdown",
                line_comment: None,
                tree_sitter_grammar: "tree-sitter-markdown",
                supports_symbol_graph: false,
            },
            Self::Shell => LanguageProfile {
                language: self,
                display_name: "Shell",
                line_comment: Some("#"),
                tree_sitter_grammar: "tree-sitter-bash",
                supports_symbol_graph: false,
            },
            Self::Sql => LanguageProfile {
                language: self,
                display_name: "SQL",
                line_comment: Some("--"),
                tree_sitter_grammar: "tree-sitter-sql",
                supports_symbol_graph: false,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_languages_and_reports_grammar_capabilities() {
        assert_eq!(
            SupportedLanguage::from_path("crates/editor_core/src/lib.rs"),
            Some(SupportedLanguage::Rust)
        );
        assert_eq!(
            SupportedLanguage::from_path("src/data/implementedFiles.ts"),
            Some(SupportedLanguage::TypeScript)
        );
        assert_eq!(
            SupportedLanguage::from_path("Cargo.toml"),
            Some(SupportedLanguage::Toml)
        );
        assert_eq!(SupportedLanguage::from_path("README"), None);

        let rust_prof = SupportedLanguage::Rust.profile();
        assert!(rust_prof.supports_symbol_graph);
        assert_eq!(rust_prof.line_comment, Some("//"));

        let json_prof = SupportedLanguage::Json.profile();
        assert!(!json_prof.supports_symbol_graph);
        assert_eq!(json_prof.line_comment, None);
    }
}
