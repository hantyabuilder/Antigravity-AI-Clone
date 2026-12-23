//! Module `mcp_ecosystem::schema_sanitizer::schema_sanitizer_types`.
//!
//! Domain responsibility: target LLM provider schema dialects (Anthropic,
//! OpenAI strict mode, Gemini function declarations, llama.cpp GBNF), dialect
//! detection, and sanitization rewrite rule descriptors.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::error::{McpEcosystemError, Result};

/// Target LLM provider dialect determining which JSON Schema keywords are allowed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderSchemaTarget {
    #[default]
    AnthropicMessages,
    OpenAiResponsesStrict,
    GeminiFunctionDeclarations,
    LlamaCppGbnf,
}

impl ProviderSchemaTarget {
    /// Returns `true` when the target requires `additionalProperties: false` on objects.
    #[must_use]
    pub const fn requires_closed_objects(self) -> bool {
        matches!(self, Self::OpenAiResponsesStrict | Self::LlamaCppGbnf)
    }

    /// Returns `true` when `$defs` / `$ref` must be flattened inline before dispatch.
    #[must_use]
    pub const fn requires_inlined_refs(self) -> bool {
        matches!(
            self,
            Self::GeminiFunctionDeclarations | Self::LlamaCppGbnf
        )
    }
}

/// Detected incoming JSON Schema draft version from an external MCP tool server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SchemaDraftVersion {
    Draft04,
    Draft07,
    Draft202012,
    #[default]
    Unspecified,
}

impl SchemaDraftVersion {
    /// Infers schema draft version from the root `$schema` URI field.
    #[must_use]
    pub fn detect(schema: &Value) -> Self {
        let Some(uri) = schema.get("$schema").and_then(Value::as_str) else {
            return Self::Unspecified;
        };
        if uri.contains("2020-12") {
            Self::Draft202012
        } else if uri.contains("draft-07") {
            Self::Draft07
        } else if uri.contains("draft-04") {
            Self::Draft04
        } else {
            Self::Unspecified
        }
    }
}

/// Individual transformation record emitted for diagnostic tool inspection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaRewriteNote {
    pub json_pointer: String,
    pub action: String,
    pub keyword: String,
}

/// Policy enforcing provider-specific schema safety limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialectSanitizationPolicy {
    pub target: ProviderSchemaTarget,
    pub max_nesting_depth: usize,
    pub max_properties_per_object: usize,
    pub strip_examples: bool,
}

impl Default for DialectSanitizationPolicy {
    fn default() -> Self {
        Self {
            target: ProviderSchemaTarget::AnthropicMessages,
            max_nesting_depth: 10,
            max_properties_per_object: 128,
            strip_examples: false,
        }
    }
}

impl DialectSanitizationPolicy {
    /// Validates positive nesting depth and property bounds.
    pub fn validate(&self) -> Result<()> {
        if self.max_nesting_depth == 0 || self.max_properties_per_object == 0 {
            return Err(McpEcosystemError::InvalidState(
                "schema sanitization depth and property caps must be > 0".to_owned(),
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn detects_schema_drafts_and_provider_requirements() -> Result<()> {
        let s2020 = json!({ "$schema": "https://json-schema.org/draft/2020-12/schema" });
        let s07 = json!({ "$schema": "http://json-schema.org/draft-07/schema#" });
        assert_eq!(
            SchemaDraftVersion::detect(&s2020),
            SchemaDraftVersion::Draft202012
        );
        assert_eq!(SchemaDraftVersion::detect(&s07), SchemaDraftVersion::Draft07);

        assert!(ProviderSchemaTarget::OpenAiResponsesStrict.requires_closed_objects());
        assert!(ProviderSchemaTarget::GeminiFunctionDeclarations.requires_inlined_refs());

        DialectSanitizationPolicy::default().validate()?;
        let bad = DialectSanitizationPolicy {
            max_nesting_depth: 0,
            ..DialectSanitizationPolicy::default()
        };
        assert!(bad.validate().is_err());
        Ok(())
    }
}
