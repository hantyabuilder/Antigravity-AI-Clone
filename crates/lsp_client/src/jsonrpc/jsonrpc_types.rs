//! Module `lsp_client::jsonrpc::jsonrpc_types`.
//!
//! Domain responsibility: standard JSON-RPC 2.0 / LSP 3.17 error codes,
//! single-or-batch message envelopes, in-flight request deadline tracking,
//! method category routing, and framing statistics.

use serde::{Deserialize, Serialize};

use crate::error::{LspClientError, Result};

use super::jsonrpc_codec::{JsonRpcMessage, RequestId};

/// Standard JSON-RPC 2.0 and LSP 3.17 reserved error codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum JsonRpcErrorCode {
    ParseError,
    InvalidRequest,
    MethodNotFound,
    InvalidParams,
    InternalError,
    ServerNotInitialized,
    RequestFailed,
    ServerCancelled,
    ContentModified,
    RequestCancelled,
    Custom(i64),
}

impl JsonRpcErrorCode {
    /// Numeric wire code sent in `JsonRpcErrorObject::code`.
    #[must_use]
    pub const fn code(self) -> i64 {
        match self {
            Self::ParseError => -32700,
            Self::InvalidRequest => -32600,
            Self::MethodNotFound => -32601,
            Self::InvalidParams => -32602,
            Self::InternalError => -32603,
            Self::ServerNotInitialized => -32002,
            Self::RequestFailed => -32803,
            Self::ServerCancelled => -32802,
            Self::ContentModified => -32801,
            Self::RequestCancelled => -32800,
            Self::Custom(val) => val,
        }
    }

    /// Maps an arbitrary integer error code into a typed [`JsonRpcErrorCode`].
    #[must_use]
    pub const fn from_code(code: i64) -> Self {
        match code {
            -32700 => Self::ParseError,
            -32600 => Self::InvalidRequest,
            -32601 => Self::MethodNotFound,
            -32602 => Self::InvalidParams,
            -32603 => Self::InternalError,
            -32002 => Self::ServerNotInitialized,
            -32803 => Self::RequestFailed,
            -32802 => Self::ServerCancelled,
            -32801 => Self::ContentModified,
            -32800 => Self::RequestCancelled,
            other => Self::Custom(other),
        }
    }

    /// Returns `true` when the failure is transient and safe to retry cleanly.
    #[must_use]
    pub const fn is_retryable(self) -> bool {
        matches!(
            self,
            Self::ServerCancelled | Self::ContentModified | Self::RequestCancelled
        )
    }
}

/// High-level LSP method family used to route messages to subsystems.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LspMethodCategory {
    Lifecycle,
    TextDocument,
    Workspace,
    Diagnostics,
    Window,
    Cancellation,
    Other,
}

impl LspMethodCategory {
    /// Classifies an LSP method string such as `"textDocument/completion"`.
    #[must_use]
    pub fn classify(method: &str) -> Self {
        if method == "initialize" || method == "initialized" || method == "shutdown" || method == "exit" {
            Self::Lifecycle
        } else if method == "$/cancelRequest" {
            Self::Cancellation
        } else if method == "textDocument/publishDiagnostics" || method == "textDocument/diagnostic" {
            Self::Diagnostics
        } else if method.starts_with("textDocument/") {
            Self::TextDocument
        } else if method.starts_with("workspace/") {
            Self::Workspace
        } else if method.starts_with("window/") {
            Self::Window
        } else {
            Self::Other
        }
    }
}

/// Wire envelope supporting single JSON-RPC messages or non-empty batches.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum JsonRpcEnvelope {
    Single(JsonRpcMessage),
    Batch(Vec<JsonRpcMessage>),
}

impl JsonRpcEnvelope {
    /// Validates that batch envelopes are non-empty per JSON-RPC 2.0 section 6.
    pub fn validate(&self) -> Result<()> {
        if let Self::Batch(items) = self {
            if items.is_empty() {
                return Err(LspClientError::Protocol(
                    "JSON-RPC batch envelope must not be empty".to_owned(),
                ));
            }
        }
        Ok(())
    }

    /// Number of constituent JSON-RPC messages inside this envelope.
    #[must_use]
    pub fn message_count(&self) -> usize {
        match self {
            Self::Single(_) => 1,
            Self::Batch(items) => items.len(),
        }
    }
}

/// Bookkeeping record for an outstanding client-to-server JSON-RPC request.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PendingRequestMeta {
    pub id: RequestId,
    pub method: String,
    pub category: LspMethodCategory,
    pub dispatched_at_ms: u64,
    pub timeout_ms: u64,
    pub cancelled: bool,
}

impl PendingRequestMeta {
    /// Creates metadata for an outgoing request.
    #[must_use]
    pub fn new(id: RequestId, method: impl Into<String>, dispatched_at_ms: u64, timeout_ms: u64) -> Self {
        let method = method.into();
        let category = LspMethodCategory::classify(&method);
        Self {
            id,
            method,
            category,
            dispatched_at_ms,
            timeout_ms,
            cancelled: false,
        }
    }

    /// Returns `true` when elapsed wall-clock time meets or exceeds `timeout_ms`.
    #[must_use]
    pub fn is_timed_out(&self, now_ms: u64) -> bool {
        self.timeout_ms > 0 && now_ms.saturating_sub(self.dispatched_at_ms) >= self.timeout_ms
    }
}

/// Cumulative transport framing metrics for an LSP client connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct JsonRpcTransportStats {
    pub frames_sent: u64,
    pub frames_received: u64,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub malformed_frames: u64,
    pub cancelled_requests: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_error_codes_and_retryability() {
        let code = JsonRpcErrorCode::from_code(-32801);
        assert_eq!(code, JsonRpcErrorCode::ContentModified);
        assert_eq!(code.code(), -32801);
        assert!(code.is_retryable());

        let parse = JsonRpcErrorCode::from_code(-32700);
        assert!(!parse.is_retryable());
        assert_eq!(JsonRpcErrorCode::from_code(42).code(), 42);
    }

    #[test]
    fn classifies_methods_envelopes_and_timeouts() -> Result<()> {
        assert_eq!(
            LspMethodCategory::classify("textDocument/publishDiagnostics"),
            LspMethodCategory::Diagnostics
        );
        assert_eq!(
            LspMethodCategory::classify("textDocument/hover"),
            LspMethodCategory::TextDocument
        );
        assert_eq!(
            LspMethodCategory::classify("initialize"),
            LspMethodCategory::Lifecycle
        );

        let empty_batch = JsonRpcEnvelope::Batch(Vec::new());
        assert!(empty_batch.validate().is_err());

        let single = JsonRpcEnvelope::Single(JsonRpcMessage::notification("exit", None));
        single.validate()?;
        assert_eq!(single.message_count(), 1);

        let pending = PendingRequestMeta::new(RequestId::Number(9), "textDocument/definition", 1_000, 500);
        assert!(!pending.is_timed_out(1_499));
        assert!(pending.is_timed_out(1_500));
        Ok(())
    }
}
