//! `llm_router`: Unified multi-model inference router for Antigravity Standalone.
//!
//! Supports local `llama.cpp` servers with compiled GBNF structured-output grammars
//! and `id_slot` KV-cache affinity alongside cloud providers (Anthropic, OpenAI, Gemini).

pub mod anthropic;
pub mod budget;
pub mod error;
pub mod gemini;
pub mod llamacpp;
pub mod openai;
pub mod router;
pub mod streaming;

pub use anthropic::anthropic_client::{AnthropicClient, AnthropicConfig};
pub use budget::token_budget::{BudgetSnapshot, TokenBudget, TokenUsage};
pub use error::{LlmRouterError, Result};
pub use gemini::gemini_client::{GeminiClient, GeminiConfig};
pub use llamacpp::gbnf_compiler::{GbnfCompiler, GbnfGrammar};
pub use llamacpp::kv_slot_pool::{KvSlotLease, KvSlotPool, KvSlotStats};
pub use llamacpp::llamacpp_client::{
    LlamaCppClient, LlamaCppConfig, LlamaCppResponse, LlamaCppTimings,
};
pub use openai::openai_client::{OpenAiClient, OpenAiConfig};
pub use router::router::{
    CompletionRequest, CompletionResponse, LlmRouter, ModelMessage, ModelRole, ProviderClients,
    ProviderKind, RouterConfig, RoutingTarget,
};
pub use streaming::event_stream::{
    EventStreamReceiver, EventStreamSender, StreamEvent, StreamSummary, create_event_stream,
};

/// Workspace identifier constant for the `llm_router` crate.
pub const CRATE_NAME: &str = "llm_router";

/// Total Rust source files scaffolded inside this crate.
pub const SCAFFOLD_FILE_COUNT: usize = 95;

/// Returns diagnostic metadata describing this crate's compiled topology.
#[must_use]
pub fn crate_descriptor() -> CrateDescriptor {
    CrateDescriptor {
        name: CRATE_NAME,
        module_count: 7,
        source_file_count: SCAFFOLD_FILE_COUNT,
    }
}

/// Static descriptor exposed for workspace verification and telemetry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CrateDescriptor {
    pub name: &'static str,
    pub module_count: usize,
    pub source_file_count: usize,
}
