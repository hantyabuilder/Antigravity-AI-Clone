//! Module `llm_router::openai::structured_output`.
//!
//! Domain responsibility: constructing and validating OpenAI `response_format`
//! strict JSON Schema envelopes (`strict: true`, `additionalProperties: false`)
//! so agent tool/plan outputs decode cleanly without syntax drift.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tracing::debug;

use crate::error::{LlmRouterError, Result};

/// OpenAI `text.format` / `response_format` payload enforcing a strict JSON Schema.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StructuredOutputSpec {
    pub name: String,
    pub strict: bool,
    pub schema: Value,
}

impl StructuredOutputSpec {
    /// Builds and normalizes a strict OpenAI structured-output envelope from `schema`.
    pub fn build_strict(name: impl Into<String>, schema: Value) -> Result<Self> {
        let clean_name = validate_schema_name(&name.into())?;
        let mut normalized = schema;
        enforce_strict_object_rules(&mut normalized)?;
        debug!(
            target: "llm_router",
            schema_name = %clean_name,
            "compiled strict OpenAI structured output schema"
        );
        Ok(Self {
            name: clean_name,
            strict: true,
            schema: normalized,
        })
    }

    /// Serializes into the wire JSON shape accepted by OpenAI Responses / Chat Completions APIs.
    #[must_use]
    pub fn to_response_format_json(&self) -> Value {
        json!({
            "type": "json_schema",
            "json_schema": {
                "name": self.name,
                "strict": self.strict,
                "schema": self.schema,
            }
        })
    }
}

fn validate_schema_name(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.len() > 64 {
        return Err(LlmRouterError::InvalidState(
            "OpenAI structured output schema name must be 1..=64 characters".to_owned(),
        ));
    }
    if !trimmed
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(LlmRouterError::InvalidState(format!(
            "invalid schema name '{trimmed}': only [a-zA-Z0-9_-] allowed"
        )));
    }
    Ok(trimmed.to_owned())
}

fn enforce_strict_object_rules(node: &mut Value) -> Result<()> {
    let Some(obj) = node.as_object_mut() else {
        return Err(LlmRouterError::InvalidState(
            "JSON Schema node must be a JSON object".to_owned(),
        ));
    };

    if obj.get("type").and_then(Value::as_str) == Some("object") {
        obj.insert("additionalProperties".to_owned(), Value::Bool(false));
        if let Some(props) = obj.get("properties").and_then(Value::as_object) {
            let keys: Vec<Value> = props.keys().map(|k| Value::String(k.clone())).collect();
            if !obj.contains_key("required") {
                obj.insert("required".to_owned(), Value::Array(keys));
            }
        }
    }

    if let Some(props) = obj.get_mut("properties").and_then(Value::as_object_mut) {
        for val in props.values_mut() {
            enforce_strict_object_rules(val)?;
        }
    }
    if let Some(items) = obj.get_mut("items") {
        if items.is_object() {
            enforce_strict_object_rules(items)?;
        }
    }
    if let Some(defs) = obj.get_mut("$defs").and_then(Value::as_object_mut) {
        for val in defs.values_mut() {
            enforce_strict_object_rules(val)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn injects_additional_properties_false_and_required_fields() -> Result<()> {
        let raw = json!({
            "type": "object",
            "properties": {
                "summary": { "type": "string" },
                "files": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "path": { "type": "string" }
                        }
                    }
                }
            }
        });
        let spec = StructuredOutputSpec::build_strict("edit_plan", raw)?;
        let wire = spec.to_response_format_json();
        assert_eq!(wire["json_schema"]["strict"], Value::Bool(true));
        assert_eq!(
            wire["json_schema"]["schema"]["additionalProperties"],
            Value::Bool(false)
        );
        assert_eq!(
            wire["json_schema"]["schema"]["properties"]["files"]["items"]["additionalProperties"],
            Value::Bool(false)
        );
        Ok(())
    }
}
