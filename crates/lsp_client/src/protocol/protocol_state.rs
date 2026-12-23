//! Module `lsp_client::protocol::protocol_state`.
//!
//! Domain responsibility: LSP 3.17 initialization handshake state, open document
//! version table, and negotiated server position encoding / sync granularity.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::error::{LspClientError, Result};
use crate::protocol::protocol_types::{PositionEncodingKind, TextDocumentSyncKind};

/// Handshake stage of an individual LSP language server session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LspSessionPhase {
    #[default]
    Uninitialized,
    Initializing,
    Initialized,
    ShuttingDown,
    Exited,
}

/// Live LSP 3.17 protocol session state per language server instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProtocolState {
    pub phase: LspSessionPhase,
    pub position_encoding: PositionEncodingKind,
    pub text_sync_kind: TextDocumentSyncKind,
    pub open_doc_versions: BTreeMap<String, i32>,
}

impl Default for ProtocolState {
    fn default() -> Self {
        Self {
            phase: LspSessionPhase::Uninitialized,
            position_encoding: PositionEncodingKind::Utf16,
            text_sync_kind: TextDocumentSyncKind::Incremental,
            open_doc_versions: BTreeMap::new(),
        }
    }
}

impl ProtocolState {
    /// Transitions session to `Initialized` with negotiated capabilities.
    pub fn complete_initialize(
        &mut self,
        encoding: PositionEncodingKind,
        sync_kind: TextDocumentSyncKind,
    ) {
        self.position_encoding = encoding;
        self.text_sync_kind = sync_kind;
        self.phase = LspSessionPhase::Initialized;
    }

    /// Registers a `textDocument/didOpen` document with initial version `version`.
    pub fn open_document(&mut self, uri: impl Into<String>, version: i32) -> Result<()> {
        if self.phase != LspSessionPhase::Initialized {
            return Err(LspClientError::InvalidState(
                "cannot open document before LSP initialize completes".to_owned(),
            ));
        }
        self.open_doc_versions.insert(uri.into(), version);
        Ok(())
    }

    /// Advances an open document's version on `textDocument/didChange`.
    pub fn bump_document_version(&mut self, uri: &str) -> Result<i32> {
        let ver = self.open_doc_versions.get_mut(uri).ok_or_else(|| {
            LspClientError::NotFound(format!("document '{uri}' is not open in LSP session"))
        })?;
        *ver = ver.saturating_add(1);
        Ok(*ver)
    }

    /// Closes a tracked document URI.
    pub fn close_document(&mut self, uri: &str) -> bool {
        self.open_doc_versions.remove(uri).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_initialize_before_document_tracking() {
        let mut st = ProtocolState::default();
        assert!(st.open_document("file:///main.rs", 1).is_err());
        st.complete_initialize(PositionEncodingKind::Utf8, TextDocumentSyncKind::Incremental);
        assert!(st.open_document("file:///main.rs", 1).is_ok());
        assert_eq!(st.bump_document_version("file:///main.rs").ok(), Some(2));
        assert!(st.close_document("file:///main.rs"));
    }
}
