//! Typed agent tool registry with permission gating, schema checks, and async dispatch.

use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tracing::debug;

use crate::error::{AgentOrchestratorError, Result};

/// Risk classification governing whether a tool call may run automatically.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToolRiskLevel {
    ReadOnly,
    MutatingWorkspace,
    ShellExecution,
    NetworkExternal,
}

/// Declarative contract registered for an agent-callable tool.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
    pub required_fields: Vec<String>,
    pub risk_level: ToolRiskLevel,
}

/// Incoming invocation request produced by an agent turn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCallRequest {
    pub call_id: String,
    pub tool_name: String,
    pub arguments: Value,
}

/// Structured output returned back into the agent conversation context.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCallResponse {
    pub call_id: String,
    pub is_error: bool,
    pub output: Value,
}

/// Runtime capability policy controlling allowed tool risk levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolPolicy {
    pub allow_mutating: bool,
    pub allow_shell: bool,
    pub allow_network: bool,
    pub timeout_ms: u64,
}

impl Default for ToolPolicy {
    fn default() -> Self {
        Self {
            allow_mutating: true,
            allow_shell: false,
            allow_network: false,
            timeout_ms: 15_000,
        }
    }
}

/// Async handler interface implemented by workspace tools without proc-macro dependencies.
pub trait ToolHandler: Send + Sync {
    fn invoke<'a>(
        &'a self,
        request: ToolCallRequest,
    ) -> Pin<Box<dyn Future<Output = Result<ToolCallResponse>> + Send + 'a>>;
}

struct RegisteredTool {
    definition: ToolDefinition,
    handler: Arc<dyn ToolHandler>,
    invocation_count: u64,
}

impl std::fmt::Debug for RegisteredTool {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RegisteredTool")
            .field("definition", &self.definition)
            .field("invocation_count", &self.invocation_count)
            .finish()
    }
}

/// Dispatches validated, policy-checked agent tool invocations with timeouts.
#[derive(Debug)]
pub struct ToolsEngine {
    policy: ToolPolicy,
    tools: BTreeMap<String, RegisteredTool>,
}

impl ToolsEngine {
    /// Creates a new [`ToolsEngine`] enforcing `policy`.
    #[must_use]
    pub fn new(policy: ToolPolicy) -> Self {
        Self {
            policy,
            tools: BTreeMap::new(),
        }
    }

    /// Registers a tool definition paired with its async execution handler.
    pub fn register(
        &mut self,
        definition: ToolDefinition,
        handler: Arc<dyn ToolHandler>,
    ) -> Result<()> {
        if definition.name.trim().is_empty() {
            return Err(AgentOrchestratorError::InvalidState(
                "tool name cannot be empty".to_owned(),
            ));
        }
        if self.tools.contains_key(&definition.name) {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "tool '{}' is already registered",
                definition.name
            )));
        }
        debug!(target: "agent_orchestrator", tool = %definition.name, "registered agent tool");
        self.tools.insert(
            definition.name.clone(),
            RegisteredTool {
                definition,
                handler,
                invocation_count: 0,
            },
        );
        Ok(())
    }

    /// Returns exported tool definitions suitable for LLM function declarations.
    #[must_use]
    pub fn definitions(&self) -> Vec<&ToolDefinition> {
        self.tools.values().map(|t| &t.definition).collect()
    }

    /// Validates arguments, enforces risk policy, and invokes the handler within `timeout_ms`.
    pub async fn execute(&mut self, request: ToolCallRequest) -> Result<ToolCallResponse> {
        let entry = self.tools.get_mut(&request.tool_name).ok_or_else(|| {
            AgentOrchestratorError::NotFound(format!("unknown tool '{}'", request.tool_name))
        })?;

        self.check_policy(entry.definition.risk_level, &entry.definition.name)?;
        validate_arguments(&entry.definition, &request.arguments)?;

        let handler = Arc::clone(&entry.handler);
        let timeout = Duration::from_millis(self.policy.timeout_ms.max(1));
        entry.invocation_count = entry.invocation_count.saturating_add(1);

        tokio::time::timeout(timeout, handler.invoke(request))
            .await
            .map_err(|_| {
                AgentOrchestratorError::Timeout(format!(
                    "tool invocation exceeded {}ms",
                    self.policy.timeout_ms
                ))
            })?
    }

    fn check_policy(&self, risk: ToolRiskLevel, name: &str) -> Result<()> {
        let allowed = match risk {
            ToolRiskLevel::ReadOnly => true,
            ToolRiskLevel::MutatingWorkspace => self.policy.allow_mutating,
            ToolRiskLevel::ShellExecution => self.policy.allow_shell,
            ToolRiskLevel::NetworkExternal => self.policy.allow_network,
        };
        if !allowed {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "tool '{name}' denied by policy (risk: {risk:?})"
            )));
        }
        Ok(())
    }
}

fn validate_arguments(def: &ToolDefinition, args: &Value) -> Result<()> {
    let Some(obj) = args.as_object() else {
        return Err(AgentOrchestratorError::Protocol(format!(
            "tool '{}' arguments must be a JSON object",
            def.name
        )));
    };
    for field in &def.required_fields {
        if !obj.contains_key(field) {
            return Err(AgentOrchestratorError::Protocol(format!(
                "tool '{}' missing required field '{field}'",
                def.name
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    struct EchoTool;

    impl ToolHandler for EchoTool {
        fn invoke<'a>(
            &'a self,
            request: ToolCallRequest,
        ) -> Pin<Box<dyn Future<Output = Result<ToolCallResponse>> + Send + 'a>> {
            Box::pin(async move {
                Ok(ToolCallResponse {
                    call_id: request.call_id,
                    is_error: false,
                    output: request.arguments,
                })
            })
        }
    }

    #[tokio::test]
    async fn validates_arguments_and_enforces_risk_policy() -> Result<()> {
        let mut engine = ToolsEngine::new(ToolPolicy::default());
        engine.register(
            ToolDefinition {
                name: "read_file".to_owned(),
                description: "Read a workspace file".to_owned(),
                input_schema: json!({"type":"object"}),
                required_fields: vec!["path".to_owned()],
                risk_level: ToolRiskLevel::ReadOnly,
            },
            Arc::new(EchoTool),
        )?;
        engine.register(
            ToolDefinition {
                name: "run_shell".to_owned(),
                description: "Execute command".to_owned(),
                input_schema: json!({"type":"object"}),
                required_fields: vec!["cmd".to_owned()],
                risk_level: ToolRiskLevel::ShellExecution,
            },
            Arc::new(EchoTool),
        )?;

        let ok = engine
            .execute(ToolCallRequest {
                call_id: "c1".to_owned(),
                tool_name: "read_file".to_owned(),
                arguments: json!({"path":"src/lib.rs"}),
            })
            .await?;
        assert!(!ok.is_error);

        let missing = engine
            .execute(ToolCallRequest {
                call_id: "c2".to_owned(),
                tool_name: "read_file".to_owned(),
                arguments: json!({}),
            })
            .await;
        assert!(missing.is_err());

        let denied = engine
            .execute(ToolCallRequest {
                call_id: "c3".to_owned(),
                tool_name: "run_shell".to_owned(),
                arguments: json!({"cmd":"ls"}),
            })
            .await;
        assert!(denied.is_err());
        Ok(())
    }
}
