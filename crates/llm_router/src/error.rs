//! Typed error definitions for `llm_router`.

use thiserror::Error;

/// Canonical error enum returned by operations in `llm_router`.
#[derive(Debug, Error)]
pub enum LlmRouterError {
    /// Underlying I/O failure.
    #[error("io failure in llm_router: {0}")]
    Io(#[from] std::io::Error),

    /// HTTP client or transport failure.
    #[error("http failure in llm_router: {0}")]
    Http(#[from] reqwest::Error),

    /// JSON serialization or deserialization failure.
    #[error("serialization failure in llm_router: {0}")]
    Serialization(#[from] serde_json::Error),

    /// Requested model, provider, or KV slot could not be located.
    #[error("resource not found in llm_router: {0}")]
    NotFound(String),

    /// Component entered an invalid lifecycle state.
    #[error("invalid state in llm_router: {0}")]
    InvalidState(String),

    /// Operation exceeded its configured budget or deadline.
    #[error("operation timed out in llm_router: {0}")]
    Timeout(String),

    /// Protocol framing or contract violation.
    #[error("protocol error in llm_router: {0}")]
    Protocol(String),

    /// Upstream provider returned a non-success HTTP status.
    #[error("provider {provider} returned HTTP {status}: {body}")]
    ProviderStatus {
        provider: String,
        status: u16,
        body: String,
    },

    /// Token or cost budget would be exceeded by dispatching the request.
    #[error("token budget exceeded: requested {requested}, remaining {remaining}")]
    BudgetExceeded { requested: u64, remaining: u64 },

    /// Failed to compile a JSON Schema into a valid GBNF grammar.
    #[error("invalid GBNF grammar definition: {0}")]
    InvalidGrammar(String),

    /// No local KV-cache slots are currently available to satisfy the request.
    #[error("all {capacity} llama.cpp KV slots are currently busy")]
    SlotPoolExhausted { capacity: usize },

    /// Stream consumer or producer closed unexpectedly.
    #[error("stream closed unexpectedly: {0}")]
    StreamClosed(String),
}

/// Convenience result alias scoped to `LlmRouterError`.
pub type Result<T> = std::result::Result<T, LlmRouterError>;
