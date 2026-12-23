//! Module `lsp_client::protocol::protocol_types`.
//!
//! Domain responsibility: LSP 3.17 core document identifiers, position encoding
//! kinds, incremental text change events, and hover/location wire schemas.

use serde::{Deserialize, Serialize};

use crate::diagnostics::diagnostics_store::LspRange;
use crate::error::{LspClientError, Result};

/// Position encoding negotiated during `initialize` per LSP 3.17.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PositionEncodingKind {
    Utf8,
    #[default]
    Utf16,
    Utf32,
}

/// Text document synchronization granularity requested by a language server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextDocumentSyncKind {
    None = 0,
    Full = 1,
    #[default]
    Incremental = 2,
}

/// Versioned document identifier sent in `textDocument/didChange` notifications.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionedTextDocumentId {
    pub uri: String,
    pub version: i32,
}

impl VersionedTextDocumentId {
    /// Validates non-empty URI and non-negative document version.
    pub fn validate(&self) -> Result<()> {
        if self.uri.trim().is_empty() {
            return Err(LspClientError::InvalidState(
                "versioned text document URI cannot be empty".to_owned(),
            ));
        }
        if self.version < 0 {
            return Err(LspClientError::InvalidState(
                "document version cannot be negative".to_owned(),
            ));
        }
        Ok(())
    }
}

/// Incremental or full-buffer content change item sent over LSP `didChange`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextDocumentContentChange {
    pub range: Option<LspRange>,
    pub text: String,
}

/// Canonical `(uri, range)` source location returned by Go-to-Definition / References.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LspLocation {
    pub uri: String,
    pub range: LspRange,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_versioned_document_identifiers() -> Result<()> {
        let doc = VersionedTextDocumentId {
            uri: "file:///workspace/src/main.rs".to_owned(),
            version: 3,
        };
        doc.validate()?;

        let bad = VersionedTextDocumentId {
            version: -1,
            ..doc
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
