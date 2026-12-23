//! Module `lsp_client::servers::servers_types`.
//!
//! Domain responsibility: language-server executable launch specifications,
//! language-ID routing entries, initialization option payloads, and health status
//! metrics for multi-server LSP workspaces.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{LspClientError, Result};

/// Built-in preset identifiers for standard workspace language servers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LanguageServerKind {
    RustAnalyzer,
    TypeScriptLanguageServer,
    Pyright,
    Gopls,
    Clangd,
    Custom,
}

/// Spawn specification for launching an out-of-process stdio language server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageServerSpec {
    pub server_id: String,
    pub kind: LanguageServerKind,
    pub language_ids: Vec<String>,
    pub command: String,
    pub args: Vec<String>,
    pub env_overrides: BTreeMap<String, String>,
    pub initialization_options: Option<Value>,
}

impl LanguageServerSpec {
    /// Preset launch descriptor for `rust-analyzer`.
    #[must_use]
    pub fn rust_analyzer() -> Self {
        Self {
            server_id: "rust-analyzer".to_owned(),
            kind: LanguageServerKind::RustAnalyzer,
            language_ids: vec!["rust".to_owned()],
            command: "rust-analyzer".to_owned(),
            args: Vec::new(),
            env_overrides: BTreeMap::new(),
            initialization_options: None,
        }
    }

    /// Validates non-empty server identifier, command binary, and language bindings.
    pub fn validate(&self) -> Result<()> {
        if self.server_id.trim().is_empty() || self.command.trim().is_empty() {
            return Err(LspClientError::InvalidState(
                "language server_id and command cannot be empty".to_owned(),
            ));
        }
        if self.language_ids.is_empty() {
            return Err(LspClientError::InvalidState(format!(
                "language server '{}' must declare at least one language_id",
                self.server_id
            )));
        }
        Ok(())
    }

    /// Returns `true` if this server handles the given LSP `languageId`.
    #[must_use]
    pub fn supports_language(&self, language_id: &str) -> bool {
        self.language_ids
            .iter()
            .any(|id| id.eq_ignore_ascii_case(language_id))
    }
}

/// Runtime telemetry snapshot for an active language server instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageServerMetrics {
    pub server_id: String,
    pub open_documents: usize,
    pub restart_count: u32,
    pub avg_hover_latency_ms: u64,
    pub memory_rss_mb: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_server_specs_and_language_matching() -> Result<()> {
        let ra = LanguageServerSpec::rust_analyzer();
        ra.validate()?;
        assert!(ra.supports_language("Rust"));
        assert!(!ra.supports_language("python"));

        let missing_langs = LanguageServerSpec {
            language_ids: Vec::new(),
            ..ra
        };
        assert!(missing_langs.validate().is_err());
        Ok(())
    }
}
