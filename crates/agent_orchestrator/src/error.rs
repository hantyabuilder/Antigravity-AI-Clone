//! Typed error definitions for `agent_orchestrator`.

use thiserror::Error;

/// Canonical error enum returned by operations in `agent_orchestrator`.
#[derive(Debug, Error)]
pub enum AgentOrchestratorError {
    /// Underlying I/O failure.
    #[error("io failure in agent_orchestrator: {0}")]
    Io(#[from] std::io::Error),

    /// JSON serialization or deserialization failure.
    #[error("serialization failure in agent_orchestrator: {0}")]
    Serialization(#[from] serde_json::Error),

    /// Error propagated from the model router.
    #[error("llm router failure: {0}")]
    Llm(#[from] llm_router::LlmRouterError),

    /// Requested task, plan, or sub-agent could not be located.
    #[error("resource not found in agent_orchestrator: {0}")]
    NotFound(String),

    /// Component entered an invalid lifecycle state.
    #[error("invalid state in agent_orchestrator: {0}")]
    InvalidState(String),

    /// Task dependency graph contains a cycle and cannot be scheduled.
    #[error("task DAG cycle detected involving task '{0}'")]
    CyclicDependency(String),

    /// Duplicate task identifier inserted into a plan or DAG.
    #[error("duplicate task identifier '{0}'")]
    DuplicateTask(String),

    /// Task execution failed after exhausting allowed retries.
    #[error("task '{task_id}' failed after {attempts} attempt(s): {reason}")]
    TaskFailed {
        task_id: String,
        attempts: usize,
        reason: String,
    },

    /// Operation exceeded its configured budget or deadline.
    #[error("operation timed out in agent_orchestrator: {0}")]
    Timeout(String),

    /// Protocol framing or contract violation.
    #[error("protocol error in agent_orchestrator: {0}")]
    Protocol(String),
}

/// Convenience result alias scoped to `AgentOrchestratorError`.
pub type Result<T> = std::result::Result<T, AgentOrchestratorError>;
