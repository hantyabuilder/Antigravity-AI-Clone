//! JSON Schema dialect normalizer preparing MCP tool schemas for strict LLM providers.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use tracing::debug;

use crate::error::{McpEcosystemError, Result};

const UNSUPPORTED_KEYWORDS: &[&str] = &[
    "$schema",
    "$id",
    "$comment",
    "$anchor",
    "unevaluatedProperties",
    "unevaluatedItems",
    "dependentSchemas",
    "dependentRequired",
    "patternProperties",
    "propertyNames",
    "contentEncoding",
    "contentMediaType",
];

/// Controls how aggressively [`SchemaSanitizerEngine`] rewrites incoming MCP tool schemas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SanitizerConfig {
    pub max_depth: usize,
    pub strip_unsupported_keywords: bool,
    pub flatten_const_to_enum: bool,
    pub ensure_object_properties: bool,
    pub strip_additional_properties: bool,
}

impl Default for SanitizerConfig {
    fn default() -> Self {
        Self {
            max_depth: 12,
            strip_unsupported_keywords: true,
            flatten_const_to_enum: true,
            ensure_object_properties: true,
            strip_additional_properties: false,
        }
    }
}

/// Summary of mutations performed while normalizing a tool schema.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SanitizationReport {
    pub removed_keywords: usize,
    pub inlined_refs: usize,
    pub rewritten_nodes: usize,
    pub truncated_nodes: usize,
}

/// Output pairing a normalized schema with its [`SanitizationReport`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SanitizedSchema {
    pub schema: Value,
    pub report: SanitizationReport,
}

/// Sanitizes Draft-04/Draft-07/Draft 2020-12 JSON Schemas into provider-safe subsets.
#[derive(Debug, Clone)]
pub struct SchemaSanitizerEngine {
    config: SanitizerConfig,
}

impl SchemaSanitizerEngine {
    /// Validates limits and constructs a sanitizer instance.
    pub fn new(config: SanitizerConfig) -> Result<Self> {
        if config.max_depth == 0 {
            return Err(McpEcosystemError::InvalidState(
                "schema sanitizer max_depth must be greater than zero".to_owned(),
            ));
        }
        Ok(Self { config })
    }

    /// Normalizes a root MCP tool input schema, resolving local `$ref` definitions safely.
    pub fn sanitize(&self, input: &Value) -> Result<SanitizedSchema> {
        let Some(root_obj) = input.as_object() else {
            return Err(McpEcosystemError::Protocol(
                "MCP tool inputSchema must be a JSON object".to_owned(),
            ));
        };

        let mut defs = Map::new();
        for key in ["$defs", "definitions"] {
            if let Some(Value::Object(map)) = root_obj.get(key) {
                for (name, def_val) in map {
                    defs.insert(name.clone(), def_val.clone());
                }
            }
        }

        let mut report = SanitizationReport::default();
        let mut active_refs = Vec::new();
        let schema = self.sanitize_node(input, &defs, 0, &mut active_refs, &mut report);

        debug!(
            target: "mcp_ecosystem",
            removed = report.removed_keywords,
            inlined = report.inlined_refs,
            rewritten = report.rewritten_nodes,
            "sanitized MCP tool JSON schema"
        );
        Ok(SanitizedSchema { schema, report })
    }

    fn sanitize_node(
        &self,
        node: &Value,
        defs: &Map<String, Value>,
        depth: usize,
        active_refs: &mut Vec<String>,
        report: &mut SanitizationReport,
    ) -> Value {
        if depth >= self.config.max_depth {
            report.truncated_nodes = report.truncated_nodes.saturating_add(1);
            return json!({ "type": "object", "properties": {} });
        }

        let Some(obj) = node.as_object() else {
            return node.clone();
        };

        // Resolve local `#/$defs/...` or `#/definitions/...` references with cycle protection.
        if let Some(Value::String(ref_path)) = obj.get("$ref") {
            let def_key = ref_path
                .strip_prefix("#/$defs/")
                .or_else(|| ref_path.strip_prefix("#/definitions/"));
            if let Some(key) = def_key {
                if active_refs.iter().any(|r| r == key) {
                    report.truncated_nodes = report.truncated_nodes.saturating_add(1);
                    return json!({ "type": "object", "description": format!("recursive ref {key}") });
                }
                if let Some(target) = defs.get(key) {
                    report.inlined_refs = report.inlined_refs.saturating_add(1);
                    active_refs.push(key.to_owned());
                    let resolved = self.sanitize_node(target, defs, depth + 1, active_refs, report);
                    active_refs.pop();
                    return resolved;
                }
            }
        }

        let mut out = Map::new();
        for (key, value) in obj {
            if key == "$defs" || key == "definitions" {
                report.removed_keywords = report.removed_keywords.saturating_add(1);
                continue;
            }
            if self.config.strip_unsupported_keywords && UNSUPPORTED_KEYWORDS.contains(&key.as_str()) {
                report.removed_keywords = report.removed_keywords.saturating_add(1);
                continue;
            }
            if self.config.strip_additional_properties && key == "additionalProperties" {
                report.removed_keywords = report.removed_keywords.saturating_add(1);
                continue;
            }

            if self.config.flatten_const_to_enum && key == "const" {
                out.insert("enum".to_owned(), Value::Array(vec![value.clone()]));
                report.rewritten_nodes = report.rewritten_nodes.saturating_add(1);
                continue;
            }

            // Convert Draft-07 `type: ["string", "null"]` into single type + `nullable: true`.
            if key == "type" {
                if let Some(arr) = value.as_array() {
                    let non_null: Vec<String> = arr
                        .iter()
                        .filter_map(Value::as_str)
                        .filter(|t| *t != "null")
                        .map(str::to_owned)
                        .collect();
                    let has_null = arr.iter().any(|v| v.as_str() == Some("null"));
                    if non_null.len() == 1 {
                        out.insert("type".to_owned(), Value::String(non_null[0].clone()));
                        if has_null {
                            out.insert("nullable".to_owned(), Value::Bool(true));
                        }
                        report.rewritten_nodes = report.rewritten_nodes.saturating_add(1);
                        continue;
                    }
                }
            }

            match key.as_str() {
                "properties" => {
                    if let Some(props) = value.as_object() {
                        let mut clean_props = Map::new();
                        for (prop_name, prop_schema) in props {
                            clean_props.insert(
                                prop_name.clone(),
                                self.sanitize_node(prop_schema, defs, depth + 1, active_refs, report),
                            );
                        }
                        out.insert("properties".to_owned(), Value::Object(clean_props));
                    }
                }
                "items" => {
                    out.insert(
                        "items".to_owned(),
                        self.sanitize_node(value, defs, depth + 1, active_refs, report),
                    );
                }
                "anyOf" | "oneOf" | "allOf" => {
                    if let Some(variants) = value.as_array() {
                        let clean_variants: Vec<Value> = variants
                            .iter()
                            .map(|v| self.sanitize_node(v, defs, depth + 1, active_refs, report))
                            .collect();
                        out.insert(key.clone(), Value::Array(clean_variants));
                    }
                }
                _ => {
                    out.insert(key.clone(), value.clone());
                }
            }
        }

        if self.config.ensure_object_properties
            && out.get("type").and_then(Value::as_str) == Some("object")
            && !out.contains_key("properties")
        {
            out.insert("properties".to_owned(), Value::Object(Map::new()));
            report.rewritten_nodes = report.rewritten_nodes.saturating_add(1);
        }

        Value::Object(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inlines_defs_rewrites_const_and_strips_draft_keywords() -> Result<()> {
        let raw = json!({
            "$schema": "https://json-schema.org/draft/2020-12/schema",
            "type": "object",
            "unevaluatedProperties": false,
            "$defs": {
                "Mode": { "type": "string", "const": "fast" }
            },
            "properties": {
                "mode": { "$ref": "#/$defs/Mode" },
                "tag": { "type": ["string", "null"] },
                "meta": { "type": "object" }
            }
        });

        let sanitizer = SchemaSanitizerEngine::new(SanitizerConfig::default())?;
        let res = sanitizer.sanitize(&raw)?;
        assert!(res.schema.get("$schema").is_none());
        assert!(res.schema.get("$defs").is_none());
        assert_eq!(res.schema["properties"]["mode"]["enum"], json!(["fast"]));
        assert_eq!(res.schema["properties"]["tag"]["type"], json!("string"));
        assert_eq!(res.schema["properties"]["tag"]["nullable"], json!(true));
        assert_eq!(res.schema["properties"]["meta"]["properties"], json!({}));
        assert_eq!(res.report.inlined_refs, 1);
        Ok(())
    }

    #[test]
    fn guards_against_recursive_refs() -> Result<()> {
        let raw = json!({
            "type": "object",
            "$defs": {
                "Node": {
                    "type": "object",
                    "properties": {
                        "next": { "$ref": "#/$defs/Node" }
                    }
                }
            },
            "properties": {
                "root": { "$ref": "#/$defs/Node" }
            }
        });

        let sanitizer = SchemaSanitizerEngine::new(SanitizerConfig::default())?;
        let res = sanitizer.sanitize(&raw)?;
        assert!(res.report.truncated_nodes >= 1);
        Ok(())
    }
}
