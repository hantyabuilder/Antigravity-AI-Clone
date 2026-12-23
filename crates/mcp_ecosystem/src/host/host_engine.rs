//! Model Context Protocol (MCP) host coordinating transports, tools, and schema sanitization.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use tokio::sync::RwLock;
use tracing::{debug, info};

use crate::error::{McpEcosystemError, Result};

/// Transport configuration used to reach an MCP server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum McpTransportSpec {
    Stdio {
        command: String,
        args: Vec<String>,
        env: HashMap<String, String>,
    },
    StreamableHttp {
        endpoint_url: String,
        bearer_secret_ref: Option<String>,
    },
}

/// Static server registration entry managed by [`McpHost`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpServerSpec {
    pub server_id: String,
    pub display_name: String,
    pub transport: McpTransportSpec,
    pub request_timeout_secs: u64,
    pub enabled: bool,
}

/// Sanitized MCP tool descriptor exposed to agent planners under `server__tool`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct McpToolDescriptor {
    pub namespaced_name: String,
    pub server_id: String,
    pub raw_name: String,
    pub description: String,
    pub input_schema: Value,
}

/// Async transport abstraction enabling stdio, HTTP/SSE, and test adapters.
pub trait McpTransport: Send + Sync + 'static {
    fn send_rpc<'a>(
        &'a self,
        method: &'a str,
        params: Value,
    ) -> Pin<Box<dyn Future<Output = Result<Value>> + Send + 'a>>;
}

/// Central MCP Host registering servers, discovering tools, and dispatching RPC calls.
#[derive(Default)]
pub struct McpHost {
    servers: RwLock<HashMap<String, RegisteredServer>>,
    tools: RwLock<HashMap<String, McpToolDescriptor>>,
}

struct RegisteredServer {
    spec: McpServerSpec,
    transport: Arc<dyn McpTransport>,
}

impl std::fmt::Debug for McpHost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("McpHost").finish_non_exhaustive()
    }
}

impl McpHost {
    /// Creates an empty MCP host.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a server transport, negotiates capabilities, and indexes sanitized tools.
    pub async fn register_server(
        &self,
        spec: McpServerSpec,
        transport: Arc<dyn McpTransport>,
    ) -> Result<Vec<McpToolDescriptor>> {
        if spec.server_id.trim().is_empty() {
            return Err(McpEcosystemError::InvalidState(
                "MCP server_id cannot be empty".to_owned(),
            ));
        }

        let timeout = Duration::from_secs(spec.request_timeout_secs.max(1));
        let init_params = serde_json::json!({
            "protocolVersion": "2025-03-26",
            "capabilities": { "tools": {} },
            "clientInfo": {
                "name": "antigravity-standalone",
                "version": "0.1.0"
            }
        });

        let _init_resp = tokio::time::timeout(timeout, transport.send_rpc("initialize", init_params))
            .await
            .map_err(|_| McpEcosystemError::Timeout(format!("initialize timed out for '{}'", spec.server_id)))??;

        let list_resp = tokio::time::timeout(
            timeout,
            transport.send_rpc("tools/list", serde_json::json!({})),
        )
        .await
        .map_err(|_| McpEcosystemError::Timeout(format!("tools/list timed out for '{}'", spec.server_id)))??;

        let raw_tools = list_resp
            .get("tools")
            .and_then(Value::as_array)
            .ok_or_else(|| McpEcosystemError::Protocol("tools/list response missing 'tools' array".to_owned()))?;

        let mut registered = Vec::with_capacity(raw_tools.len());
        let mut tool_guard = self.tools.write().await;

        for raw in raw_tools {
            let raw_name = raw
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| McpEcosystemError::Protocol("tool descriptor missing 'name'".to_owned()))?;
            let description = raw
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned();
            let raw_schema = raw
                .get("inputSchema")
                .cloned()
                .unwrap_or_else(|| serde_json::json!({ "type": "object", "properties": {} }));
            let sanitized_schema = sanitize_json_schema(&raw_schema);
            let namespaced_name = format!("{}__{}", spec.server_id, raw_name);

            let descriptor = McpToolDescriptor {
                namespaced_name: namespaced_name.clone(),
                server_id: spec.server_id.clone(),
                raw_name: raw_name.to_owned(),
                description,
                input_schema: sanitized_schema,
            };
            tool_guard.insert(namespaced_name, descriptor.clone());
            registered.push(descriptor);
        }
        drop(tool_guard);

        let server_id = spec.server_id.clone();
        self.servers
            .write()
            .await
            .insert(server_id.clone(), RegisteredServer { spec, transport });

        info!(
            target: "mcp_ecosystem",
            server_id = %server_id,
            tool_count = registered.len(),
            "registered MCP server"
        );
        Ok(registered)
    }

    /// Invokes a registered tool by its namespaced name (`server__tool`).
    pub async fn call_tool(&self, namespaced_name: &str, arguments: Value) -> Result<Value> {
        let descriptor = self
            .tools
            .read()
            .await
            .get(namespaced_name)
            .cloned()
            .ok_or_else(|| McpEcosystemError::NotFound(format!("MCP tool '{namespaced_name}' not found")))?;

        let (transport, timeout) = {
            let guard = self.servers.read().await;
            let entry = guard
                .get(&descriptor.server_id)
                .ok_or_else(|| McpEcosystemError::NotFound(descriptor.server_id.clone()))?;
            if !entry.spec.enabled {
                return Err(McpEcosystemError::InvalidState(format!(
                    "MCP server '{}' is disabled",
                    descriptor.server_id
                )));
            }
            (
                Arc::clone(&entry.transport),
                Duration::from_secs(entry.spec.request_timeout_secs.max(1)),
            )
        };

        let params = serde_json::json!({
            "name": descriptor.raw_name,
            "arguments": arguments
        });
        debug!(target: "mcp_ecosystem", tool = %namespaced_name, "invoking MCP tool");
        tokio::time::timeout(timeout, transport.send_rpc("tools/call", params))
            .await
            .map_err(|_| McpEcosystemError::Timeout(format!("tool '{namespaced_name}' timed out")))?
    }

    /// Lists all sanitized tools currently registered across connected MCP servers.
    pub async fn list_tools(&self) -> Vec<McpToolDescriptor> {
        let mut items: Vec<McpToolDescriptor> =
            self.tools.read().await.values().cloned().collect();
        items.sort_by(|a, b| a.namespaced_name.cmp(&b.namespaced_name));
        items
    }
}

/// Normalizes JSON Schema drafts by stripping unsupported dialect meta-keys recursively.
#[must_use]
pub fn sanitize_json_schema(schema: &Value) -> Value {
    match schema {
        Value::Object(map) => {
            let mut clean = Map::new();
            for (key, value) in map {
                if matches!(key.as_str(), "$schema" | "$id" | "$comment") {
                    continue;
                }
                clean.insert(key.clone(), sanitize_json_schema(value));
            }
            if !clean.contains_key("type") && clean.contains_key("properties") {
                clean.insert("type".to_owned(), Value::String("object".to_owned()));
            }
            Value::Object(clean)
        }
        Value::Array(items) => Value::Array(items.iter().map(sanitize_json_schema).collect()),
        other => other.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockTransport;

    impl McpTransport for MockTransport {
        fn send_rpc<'a>(
            &'a self,
            method: &'a str,
            params: Value,
        ) -> Pin<Box<dyn Future<Output = Result<Value>> + Send + 'a>> {
            Box::pin(async move {
                match method {
                    "initialize" => Ok(serde_json::json!({ "protocolVersion": "2025-03-26" })),
                    "tools/list" => Ok(serde_json::json!({
                        "tools": [{
                            "name": "search",
                            "description": "Search repo",
                            "inputSchema": {
                                "$schema": "https://json-schema.org/draft/2020-12/schema",
                                "properties": { "query": { "type": "string" } }
                            }
                        }]
                    })),
                    "tools/call" => Ok(serde_json::json!({ "echo": params })),
                    other => Err(McpEcosystemError::Protocol(format!("unexpected method {other}"))),
                }
            })
        }
    }

    #[tokio::test]
    async fn registers_sanitizes_and_calls_mcp_tool() -> Result<()> {
        let host = McpHost::new();
        let spec = McpServerSpec {
            server_id: "docs".to_owned(),
            display_name: "Docs MCP".to_owned(),
            transport: McpTransportSpec::Stdio {
                command: "docs-mcp".to_owned(),
                args: Vec::new(),
                env: HashMap::new(),
            },
            request_timeout_secs: 5,
            enabled: true,
        };
        let tools = host.register_server(spec, Arc::new(MockTransport)).await?;
        assert_eq!(tools.len(), 1);
        assert_eq!(tools[0].namespaced_name, "docs__search");
        assert!(tools[0].input_schema.get("$schema").is_none());
        assert_eq!(tools[0].input_schema.get("type").and_then(Value::as_str), Some("object"));

        let resp = host
            .call_tool("docs__search", serde_json::json!({ "query": "rope" }))
            .await?;
        assert_eq!(resp["echo"]["name"], "search");
        Ok(())
    }
}
