//! Namespaced registry cataloging tools, resources, and prompts exposed by connected MCP servers.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tracing::debug;

use crate::error::{McpEcosystemError, Result};

/// Registered MCP tool capability qualified with its owning server namespace.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct McpToolEntry {
    pub qualified_name: String,
    pub server_id: String,
    pub tool_name: String,
    pub description: String,
    pub input_schema: Value,
}

/// Registered MCP resource descriptor indexed by URI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpResourceEntry {
    pub server_id: String,
    pub uri: String,
    pub title: String,
    pub mime_type: Option<String>,
}

/// Registered MCP prompt template qualified by server namespace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpPromptEntry {
    pub qualified_name: String,
    pub server_id: String,
    pub prompt_name: String,
    pub description: String,
}

/// Capability counts grouped under one connected MCP server namespace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamespaceSummary {
    pub server_id: String,
    pub tool_count: usize,
    pub resource_count: usize,
    pub prompt_count: usize,
}

/// Collision-free registry uniting capabilities across multiple MCP server connections.
#[derive(Debug, Default, Clone)]
pub struct RegistryEngine {
    tools: BTreeMap<String, McpToolEntry>,
    resources: BTreeMap<String, McpResourceEntry>,
    prompts: BTreeMap<String, McpPromptEntry>,
}

impl RegistryEngine {
    /// Creates an empty MCP capability registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a tool under `<server_id>::<tool_name>`, rejecting duplicate collisions.
    pub fn register_tool(
        &mut self,
        server_id: &str,
        tool_name: &str,
        description: impl Into<String>,
        input_schema: Value,
    ) -> Result<String> {
        validate_identifier(server_id, "server_id")?;
        validate_identifier(tool_name, "tool_name")?;
        let qualified = qualify(server_id, tool_name);
        if self.tools.contains_key(&qualified) {
            return Err(McpEcosystemError::InvalidState(format!(
                "duplicate MCP tool registration '{qualified}'"
            )));
        }

        self.tools.insert(
            qualified.clone(),
            McpToolEntry {
                qualified_name: qualified.clone(),
                server_id: server_id.to_owned(),
                tool_name: tool_name.to_owned(),
                description: description.into(),
                input_schema,
            },
        );
        debug!(target: "mcp_ecosystem", tool = %qualified, "registered MCP tool");
        Ok(qualified)
    }

    /// Registers a resource keyed by URI, preventing cross-server URI conflicts.
    pub fn register_resource(&mut self, entry: McpResourceEntry) -> Result<()> {
        validate_identifier(&entry.server_id, "server_id")?;
        if entry.uri.trim().is_empty() {
            return Err(McpEcosystemError::InvalidState(
                "MCP resource URI cannot be empty".to_owned(),
            ));
        }
        if let Some(existing) = self.resources.get(&entry.uri) {
            if existing.server_id != entry.server_id {
                return Err(McpEcosystemError::InvalidState(format!(
                    "resource URI '{}' already owned by server '{}'",
                    entry.uri, existing.server_id
                )));
            }
        }
        self.resources.insert(entry.uri.clone(), entry);
        Ok(())
    }

    /// Registers a prompt template under `<server_id>::<prompt_name>`.
    pub fn register_prompt(
        &mut self,
        server_id: &str,
        prompt_name: &str,
        description: impl Into<String>,
    ) -> Result<String> {
        validate_identifier(server_id, "server_id")?;
        validate_identifier(prompt_name, "prompt_name")?;
        let qualified = qualify(server_id, prompt_name);
        self.prompts.insert(
            qualified.clone(),
            McpPromptEntry {
                qualified_name: qualified.clone(),
                server_id: server_id.to_owned(),
                prompt_name: prompt_name.to_owned(),
                description: description.into(),
            },
        );
        Ok(qualified)
    }

    /// Removes all tools, resources, and prompts registered under `server_id`.
    pub fn unregister_server(&mut self, server_id: &str) -> usize {
        let before = self.tools.len() + self.resources.len() + self.prompts.len();
        self.tools.retain(|_, t| t.server_id != server_id);
        self.resources.retain(|_, r| r.server_id != server_id);
        self.prompts.retain(|_, p| p.server_id != server_id);
        let after = self.tools.len() + self.resources.len() + self.prompts.len();
        before.saturating_sub(after)
    }

    /// Looks up a tool strictly by its qualified `<server_id>::<tool_name>` identifier.
    #[must_use]
    pub fn get_tool(&self, qualified_name: &str) -> Option<&McpToolEntry> {
        self.tools.get(qualified_name)
    }

    /// Looks up a resource by exact URI.
    #[must_use]
    pub fn get_resource(&self, uri: &str) -> Option<&McpResourceEntry> {
        self.resources.get(uri)
    }

    /// Case-insensitive search across tool names and descriptions.
    #[must_use]
    pub fn search_tools(&self, query: &str) -> Vec<&McpToolEntry> {
        let needle = query.trim().to_lowercase();
        if needle.is_empty() {
            return self.tools.values().collect();
        }
        self.tools
            .values()
            .filter(|t| {
                t.qualified_name.to_lowercase().contains(&needle)
                    || t.description.to_lowercase().contains(&needle)
            })
            .collect()
    }

    /// Summarizes registered capability counts grouped by server namespace.
    #[must_use]
    pub fn summarize_namespaces(&self) -> Vec<NamespaceSummary> {
        let mut map: BTreeMap<String, NamespaceSummary> = BTreeMap::new();
        for tool in self.tools.values() {
            let entry = map.entry(tool.server_id.clone()).or_insert(NamespaceSummary {
                server_id: tool.server_id.clone(),
                tool_count: 0,
                resource_count: 0,
                prompt_count: 0,
            });
            entry.tool_count = entry.tool_count.saturating_add(1);
        }
        for res in self.resources.values() {
            let entry = map.entry(res.server_id.clone()).or_insert(NamespaceSummary {
                server_id: res.server_id.clone(),
                tool_count: 0,
                resource_count: 0,
                prompt_count: 0,
            });
            entry.resource_count = entry.resource_count.saturating_add(1);
        }
        for prompt in self.prompts.values() {
            let entry = map
                .entry(prompt.server_id.clone())
                .or_insert(NamespaceSummary {
                    server_id: prompt.server_id.clone(),
                    tool_count: 0,
                    resource_count: 0,
                    prompt_count: 0,
                });
            entry.prompt_count = entry.prompt_count.saturating_add(1);
        }
        map.into_values().collect()
    }
}

fn qualify(server_id: &str, name: &str) -> String {
    format!("{server_id}::{name}")
}

fn validate_identifier(value: &str, field: &str) -> Result<()> {
    if value.trim().is_empty() || value.contains("::") {
        return Err(McpEcosystemError::InvalidState(format!(
            "invalid MCP {field} identifier '{value}'"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn namespaces_searches_and_unregisters_server_capabilities() -> Result<()> {
        let mut reg = RegistryEngine::new();
        let q = reg.register_tool("github", "search_issues", "Find repository issues", json!({}))?;
        assert_eq!(q, "github::search_issues");
        reg.register_resource(McpResourceEntry {
            server_id: "github".to_owned(),
            uri: "repo://antigravity/README.md".to_owned(),
            title: "README".to_owned(),
            mime_type: Some("text/markdown".to_owned()),
        })?;
        reg.register_prompt("github", "pr_review", "Review pull request diff")?;

        assert!(reg.register_tool("github", "search_issues", "dup", json!({})).is_err());
        assert_eq!(reg.search_tools("issues").len(), 1);
        let summary = reg.summarize_namespaces();
        assert_eq!(summary.len(), 1);
        assert_eq!(summary[0].tool_count, 1);
        assert_eq!(summary[0].resource_count, 1);
        assert_eq!(summary[0].prompt_count, 1);

        let removed = reg.unregister_server("github");
        assert_eq!(removed, 3);
        assert!(reg.get_tool(&q).is_none());
        Ok(())
    }
}
