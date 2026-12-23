//! Module `lsp_client::protocol::protocol_engine`.
//!
//! Domain responsibility: LSP 3.17 capability negotiation, `InitializeResult`
//! parsing, position-encoding selection, and `didOpen`/`didChange`/`didClose`
//! notification builders.

use crate::error::{LspClientError, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::debug;

/// Document synchronization mode negotiated with a language server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextSyncKind {
    None,
    Full,
    Incremental,
}

/// Position encoding negotiated during `initialize`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PositionEncoding {
    Utf8,
    Utf16,
    Utf32,
}

/// Normalized subset of LSP 3.17 `ServerCapabilities`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NegotiatedCapabilities {
    pub server_name: Option<String>,
    pub server_version: Option<String>,
    pub position_encoding: PositionEncoding,
    pub text_sync: TextSyncKind,
    pub supports_hover: bool,
    pub supports_completion: bool,
    pub supports_definition: bool,
    pub supports_references: bool,
    pub supports_rename: bool,
    pub supports_code_action: bool,
    pub supports_formatting: bool,
    pub supports_diagnostics_pull: bool,
    pub completion_triggers: Vec<String>,
}

/// Single incremental or full text change sent in `textDocument/didChange`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContentChange {
    pub start_line: u32,
    pub start_char: u32,
    pub end_line: u32,
    pub end_char: u32,
    pub text: String,
    pub full_document: bool,
}

/// Builds and validates LSP 3.17 lifecycle and synchronization payloads.
#[derive(Debug, Clone)]
pub struct ProtocolEngine {
    client_name: String,
    client_version: String,
    prefer_utf8: bool,
}

impl ProtocolEngine {
    /// Constructs a new protocol engine for the given IDE client identity.
    pub fn new(client_name: impl Into<String>, client_version: impl Into<String>, prefer_utf8: bool) -> Result<Self> {
        let name = client_name.into();
        let version = client_version.into();
        if name.trim().is_empty() || version.trim().is_empty() {
            return Err(LspClientError::InvalidState(
                "LSP client name and version must not be empty".to_owned(),
            ));
        }
        debug!(target: "lsp_client", client = %name, version = %version, "initialized ProtocolEngine");
        Ok(Self {
            client_name: name,
            client_version: version,
            prefer_utf8,
        })
    }

    /// Builds JSON-RPC params for the `initialize` handshake.
    #[must_use]
    pub fn build_initialize_params(&self, root_uri: &str, process_id: Option<u32>) -> Value {
        let encodings = if self.prefer_utf8 {
            json!(["utf-8", "utf-16"])
        } else {
            json!(["utf-16", "utf-8"])
        };
        json!({
            "processId": process_id,
            "clientInfo": {
                "name": self.client_name,
                "version": self.client_version,
            },
            "rootUri": root_uri,
            "capabilities": {
                "general": {
                    "positionEncodings": encodings,
                },
                "textDocument": {
                    "synchronization": {
                        "dynamicRegistration": false,
                        "willSave": false,
                        "didSave": true,
                    },
                    "completion": {
                        "completionItem": {
                            "snippetSupport": true,
                            "documentationFormat": ["markdown", "plaintext"],
                        }
                    },
                    "hover": { "contentFormat": ["markdown", "plaintext"] },
                    "definition": { "linkSupport": true },
                    "references": {},
                    "rename": { "prepareSupport": true },
                    "codeAction": {},
                    "diagnostic": {},
                }
            }
        })
    }

    /// Parses an `InitializeResult` JSON object into [`NegotiatedCapabilities`].
    pub fn parse_initialize_result(&self, result: &Value) -> Result<NegotiatedCapabilities> {
        let caps = result
            .get("capabilities")
            .ok_or_else(|| LspClientError::Protocol("InitializeResult missing 'capabilities'".to_owned()))?;

        let server_info = result.get("serverInfo");
        let server_name = server_info
            .and_then(|s| s.get("name"))
            .and_then(Value::as_str)
            .map(str::to_owned);
        let server_version = server_info
            .and_then(|s| s.get("version"))
            .and_then(Value::as_str)
            .map(str::to_owned);

        let position_encoding = match caps.get("positionEncoding").and_then(Value::as_str) {
            Some("utf-8") => PositionEncoding::Utf8,
            Some("utf-32") => PositionEncoding::Utf32,
            _ => PositionEncoding::Utf16,
        };

        let text_sync = parse_text_sync(caps.get("textDocumentSync"));
        let completion_provider = caps.get("completionProvider");
        let completion_triggers = completion_provider
            .and_then(|p| p.get("triggerCharacters"))
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();

        Ok(NegotiatedCapabilities {
            server_name,
            server_version,
            position_encoding,
            text_sync,
            supports_hover: is_enabled(caps.get("hoverProvider")),
            supports_completion: is_enabled(completion_provider),
            supports_definition: is_enabled(caps.get("definitionProvider")),
            supports_references: is_enabled(caps.get("referencesProvider")),
            supports_rename: is_enabled(caps.get("renameProvider")),
            supports_code_action: is_enabled(caps.get("codeActionProvider")),
            supports_formatting: is_enabled(caps.get("documentFormattingProvider")),
            supports_diagnostics_pull: is_enabled(caps.get("diagnosticProvider")),
            completion_triggers,
        })
    }

    /// Builds `textDocument/didOpen` notification params.
    #[must_use]
    pub fn build_did_open(&self, uri: &str, language_id: &str, version: i32, text: &str) -> Value {
        json!({
            "textDocument": {
                "uri": uri,
                "languageId": language_id,
                "version": version,
                "text": text,
            }
        })
    }

    /// Builds `textDocument/didChange` notification params respecting negotiated sync mode.
    #[must_use]
    pub fn build_did_change(&self, uri: &str, version: i32, changes: &[ContentChange]) -> Value {
        let encoded: Vec<Value> = changes
            .iter()
            .map(|c| {
                if c.full_document {
                    json!({ "text": c.text })
                } else {
                    json!({
                        "range": {
                            "start": { "line": c.start_line, "character": c.start_char },
                            "end": { "line": c.end_line, "character": c.end_char },
                        },
                        "text": c.text,
                    })
                }
            })
            .collect();
        json!({
            "textDocument": { "uri": uri, "version": version },
            "contentChanges": encoded,
        })
    }

    /// Builds `textDocument/didClose` notification params.
    #[must_use]
    pub fn build_did_close(&self, uri: &str) -> Value {
        json!({
            "textDocument": { "uri": uri }
        })
    }
}

fn parse_text_sync(val: Option<&Value>) -> TextSyncKind {
    let Some(v) = val else {
        return TextSyncKind::None;
    };
    let num = match v {
        Value::Number(n) => n.as_u64(),
        Value::Object(obj) => obj.get("change").and_then(Value::as_u64),
        _ => None,
    };
    match num {
        Some(1) => TextSyncKind::Full,
        Some(2) => TextSyncKind::Incremental,
        _ => TextSyncKind::None,
    }
}

fn is_enabled(val: Option<&Value>) -> bool {
    match val {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Object(_)) => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negotiates_capabilities_from_object_sync_form() -> Result<()> {
        let engine = ProtocolEngine::new("Antigravity", "0.1.0", true)?;
        let init_result = json!({
            "serverInfo": { "name": "rust-analyzer", "version": "2026-01" },
            "capabilities": {
                "positionEncoding": "utf-8",
                "textDocumentSync": { "openClose": true, "change": 2 },
                "hoverProvider": true,
                "completionProvider": { "triggerCharacters": [".", ":"] },
                "definitionProvider": { "workDoneProgress": false },
                "renameProvider": true
            }
        });
        let caps = engine.parse_initialize_result(&init_result)?;
        assert_eq!(caps.server_name.as_deref(), Some("rust-analyzer"));
        assert_eq!(caps.position_encoding, PositionEncoding::Utf8);
        assert_eq!(caps.text_sync, TextSyncKind::Incremental);
        assert!(caps.supports_hover && caps.supports_definition && caps.supports_rename);
        assert_eq!(caps.completion_triggers, vec![".", ":"]);
        Ok(())
    }

    #[test]
    fn builds_did_change_incremental_payload() -> Result<()> {
        let engine = ProtocolEngine::new("Antigravity", "0.1.0", false)?;
        let params = engine.build_did_change(
            "file:///main.rs",
            2,
            &[ContentChange {
                start_line: 1,
                start_char: 0,
                end_line: 1,
                end_char: 3,
                text: "let".to_owned(),
                full_document: false,
            }],
        );
        assert_eq!(params["textDocument"]["version"], json!(2));
        assert_eq!(params["contentChanges"][0]["text"], json!("let"));
        Ok(())
    }
}
