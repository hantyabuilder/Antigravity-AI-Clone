//! Module `agent_orchestrator::tools::tools_types`.
//!
//! Domain responsibility: tool domain classifications, approval gates, workspace
//! catalog presets, and execution audit metrics for `agent_orchestrator::tools`.

use crate::error::{AgentOrchestratorError, Result};
use crate::tools::tools_engine::{ToolDefinition, ToolRiskLevel};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;
use tracing::debug;

/// Functional category organizing agent-callable tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToolDomain {
    Filesystem,
    CodebaseSearch,
    TerminalPty,
    GitVcs,
    BrowserQa,
    McpExternal,
}

/// Interactive confirmation requirement before executing a tool call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalGate {
    AutoAllow,
    NotifyOnly,
    RequireUserApproval,
}

/// Rich catalog entry pairing a [`ToolDefinition`] with domain and approval rules.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CatalogToolEntry {
    pub definition: ToolDefinition,
    pub domain: ToolDomain,
    pub approval: ApprovalGate,
    pub supports_parallel: bool,
}

/// Per-tool invocation telemetry counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct ToolExecutionMetrics {
    pub total_calls: u64,
    pub succeeded_calls: u64,
    pub failed_calls: u64,
    pub cumulative_duration_ms: u64,
}

impl ToolExecutionMetrics {
    /// Average observed latency in milliseconds (0 when no calls recorded).
    #[must_use]
    pub fn avg_duration_ms(&self) -> u64 {
        if self.total_calls == 0 {
            0
        } else {
            self.cumulative_duration_ms / self.total_calls
        }
    }
}

/// Structured audit record emitted when an agent invokes any workspace tool.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolAuditRecord {
    pub call_id: String,
    pub tool_name: String,
    pub domain: ToolDomain,
    pub approved_automatically: bool,
    pub succeeded: bool,
    pub duration_ms: u64,
}

/// Validated registry of core workspace tools and live execution telemetry.
#[derive(Debug, Clone, Default)]
pub struct WorkspaceToolCatalog {
    entries: BTreeMap<String, CatalogToolEntry>,
    metrics: BTreeMap<String, ToolExecutionMetrics>,
}

impl WorkspaceToolCatalog {
    /// Creates an empty tool catalog.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Initializes a catalog populated with standard Antigravity IDE tools.
    pub fn with_builtin_workspace_tools() -> Result<Self> {
        let mut catalog = Self::new();
        let builtins = [
            CatalogToolEntry {
                definition: ToolDefinition {
                    name: "read_file".to_owned(),
                    description: "Reads a UTF-8 file inside the workspace path jail.".to_owned(),
                    input_schema: json!({
                        "type": "object",
                        "properties": { "path": { "type": "string" } },
                        "required": ["path"]
                    }),
                    required_fields: vec!["path".to_owned()],
                    risk_level: ToolRiskLevel::ReadOnly,
                },
                domain: ToolDomain::Filesystem,
                approval: ApprovalGate::AutoAllow,
                supports_parallel: true,
            },
            CatalogToolEntry {
                definition: ToolDefinition {
                    name: "apply_patch".to_owned(),
                    description: "Applies an atomic multi-hunk edit to a workspace file.".to_owned(),
                    input_schema: json!({
                        "type": "object",
                        "properties": { "path": { "type": "string" }, "patch": { "type": "string" } },
                        "required": ["path", "patch"]
                    }),
                    required_fields: vec!["path".to_owned(), "patch".to_owned()],
                    risk_level: ToolRiskLevel::MutatingWorkspace,
                },
                domain: ToolDomain::Filesystem,
                approval: ApprovalGate::NotifyOnly,
                supports_parallel: false,
            },
            CatalogToolEntry {
                definition: ToolDefinition {
                    name: "hybrid_search".to_owned(),
                    description: "Queries BM25 + semantic vector index with RRF fusion.".to_owned(),
                    input_schema: json!({
                        "type": "object",
                        "properties": { "query": { "type": "string" } },
                        "required": ["query"]
                    }),
                    required_fields: vec!["query".to_owned()],
                    risk_level: ToolRiskLevel::ReadOnly,
                },
                domain: ToolDomain::CodebaseSearch,
                approval: ApprovalGate::AutoAllow,
                supports_parallel: true,
            },
            CatalogToolEntry {
                definition: ToolDefinition {
                    name: "run_terminal_command".to_owned(),
                    description: "Executes a sandboxed command after Bash AST inspection.".to_owned(),
                    input_schema: json!({
                        "type": "object",
                        "properties": { "command": { "type": "string" } },
                        "required": ["command"]
                    }),
                    required_fields: vec!["command".to_owned()],
                    risk_level: ToolRiskLevel::ShellExecution,
                },
                domain: ToolDomain::TerminalPty,
                approval: ApprovalGate::RequireUserApproval,
                supports_parallel: false,
            },
        ];

        for entry in builtins {
            catalog.register(entry)?;
        }
        Ok(catalog)
    }

    /// Validates tool identifier syntax and JSON Schema object structure before registration.
    pub fn register(&mut self, entry: CatalogToolEntry) -> Result<()> {
        let name = entry.definition.name.as_str();
        if !is_valid_tool_name(name) {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "invalid tool identifier '{name}' (must be lowercase snake_case ASCII)"
            )));
        }
        if !entry.definition.input_schema.is_object() {
            return Err(AgentOrchestratorError::InvalidState(format!(
                "tool '{name}' input_schema must be a JSON object"
            )));
        }
        debug!(target: "agent_orchestrator", tool = name, domain = ?entry.domain, "registered workspace tool");
        self.metrics.entry(name.to_owned()).or_default();
        self.entries.insert(name.to_owned(), entry);
        Ok(())
    }

    /// Records invocation timing and status for `tool_name`.
    pub fn record_execution(&mut self, tool_name: &str, succeeded: bool, duration_ms: u64) -> Result<()> {
        if !self.entries.contains_key(tool_name) {
            return Err(AgentOrchestratorError::NotFound(format!(
                "unknown catalog tool '{tool_name}'"
            )));
        }
        let stats = self.metrics.entry(tool_name.to_owned()).or_default();
        stats.total_calls = stats.total_calls.saturating_add(1);
        if succeeded {
            stats.succeeded_calls = stats.succeeded_calls.saturating_add(1);
        } else {
            stats.failed_calls = stats.failed_calls.saturating_add(1);
        }
        stats.cumulative_duration_ms = stats.cumulative_duration_ms.saturating_add(duration_ms);
        Ok(())
    }

    /// Lists all registered tools belonging to `domain`.
    #[must_use]
    pub fn by_domain(&self, domain: ToolDomain) -> Vec<&CatalogToolEntry> {
        self.entries
            .values()
            .filter(|e| e.domain == domain)
            .collect()
    }

    /// Returns telemetry counters for `tool_name`.
    #[must_use]
    pub fn metrics(&self, tool_name: &str) -> Option<ToolExecutionMetrics> {
        self.metrics.get(tool_name).copied()
    }
}

fn is_valid_tool_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_builtin_catalog_and_tracks_metrics() -> Result<()> {
        let mut catalog = WorkspaceToolCatalog::with_builtin_workspace_tools()?;
        assert_eq!(catalog.by_domain(ToolDomain::Filesystem).len(), 2);
        catalog.record_execution("read_file", true, 12)?;
        catalog.record_execution("read_file", true, 18)?;

        let m = catalog.metrics("read_file");
        assert_eq!(m.map(|x| x.avg_duration_ms()), Some(15));
        assert_eq!(m.map(|x| x.succeeded_calls), Some(2));
        Ok(())
    }

    #[test]
    fn rejects_invalid_tool_name_or_non_object_schema() -> Result<()> {
        let mut catalog = WorkspaceToolCatalog::new();
        let bad = CatalogToolEntry {
            definition: ToolDefinition {
                name: "BadCamelTool".to_owned(),
                description: "Invalid".to_owned(),
                input_schema: json!({ "type": "object" }),
                required_fields: Vec::new(),
                risk_level: ToolRiskLevel::ReadOnly,
            },
            domain: ToolDomain::Filesystem,
            approval: ApprovalGate::AutoAllow,
            supports_parallel: true,
        };
        assert!(catalog.register(bad).is_err());
        Ok(())
    }
}
